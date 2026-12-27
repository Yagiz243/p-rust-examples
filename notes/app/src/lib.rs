//! Notebook: a real sign-in, and notes kept on a server.
use notes_types::{Note, NewNote};
use accounts_types::{Credentials, Session};
use p_rust::http::{Error, Request, Response};
use p_rust::*;

/// Address of the server. For a real one: `NOTES_SERVER=https://… p-rust build android`.
const SERVER: &str = match option_env!("NOTES_SERVER") {
    Some(address) => address,
    // The Android emulator sees the computer at 10.0.2.2.
    None if cfg!(target_os = "android") => "http://10.0.2.2:3000",
    None => "http://localhost:3000",
};

#[derive(Default)]
pub struct Notebook {
    session: Option<Session>,
    name: String,
    password: String,
    notes: Vec<Note>,
    draft: String,
    waiting: bool,
    error: Option<String>,
}

#[derive(Clone)]
pub enum Msg {
    Name(String),
    Password(String),
    SignIn,
    SignUp,
    SignedIn(Result<Session, Error>),
    SignOut,
    Refresh,
    Notes(Result<Vec<Note>, Error>),
    Write(String),
    Add,
    Added(Result<Note, Error>),
    Delete(i64),
    Deleted(i64, Result<String, Error>),
    Ignore,
}

impl Notebook {
    fn enter(&mut self, path: &str, ctx: &mut Ctx<Msg>) {
        if self.waiting {
            return;
        }
        self.waiting = true;
        self.error = None;
        let credentials = Credentials {
            name: self.name.trim().to_string(),
            password: self.password.clone(),
        };
        ctx.send(Request::post(format!("{SERVER}{path}")).json(&credentials), |r| {
            Msg::SignedIn(r.json())
        });
    }

    fn load_notes(&mut self, ctx: &mut Ctx<Msg>) {
        if let Some(session) = &self.session {
            self.waiting = true;
            let request = Request::get(format!("{SERVER}/notes")).bearer(&session.token);
            ctx.send(request, |r| Msg::Notes(r.json()));
        }
    }

    fn fail(&mut self, error: Error) {
        self.error = Some(match error {
            Error::Unreachable => "Server unreachable. Check your connection.".into(),
            // The token is no longer valid: back to the sign-in page.
            Error::Status(401, _) if self.session.is_some() => {
                *self = Notebook::default();
                "Your session has ended. Sign in again.".into()
            }
            Error::Status(500.., _) | Error::Invalid(_) => "The server had a problem.".into(),
            Error::Status(_, message) => message,
        });
    }

    fn sign_in_page(&self) -> Widget<Msg> {
        let mut body = vec![
            text("Sign in, or create an account with the same form."),
            text_field("Name", &self.name).placeholder("Your name").on_input(Msg::Name),
            text_field("Password", &self.password)
                .password()
                .placeholder("8 characters or more")
                .on_input(Msg::Password)
                .on_submit(Msg::SignIn),
        ];
        body.extend(self.error.as_ref().map(|e| text(e).style(Style::Error)));
        if self.waiting {
            body.push(loading());
        } else {
            body.push(button("Sign in").primary().on_click(Msg::SignIn));
            body.push(button("Create an account").on_click(Msg::SignUp));
        }
        screen("Notebook", body).subtitle("Your notes, kept on the server.")
    }

    fn notes_page(&self, session: &Session) -> Widget<Msg> {
        let mut add = button("Add").primary();
        if !self.draft.trim().is_empty() && !self.waiting {
            add = add.on_click(Msg::Add);
        }
        let mut body = vec![
            text_field("New note", &self.draft)
                .on_input(Msg::Write)
                .on_submit(Msg::Add),
            add,
        ];
        body.extend(self.error.as_ref().map(|e| text(e).style(Style::Error)));
        if self.waiting {
            body.push(loading());
        } else if self.notes.is_empty() {
            body.push(text("No notes yet.").center());
        }
        body.extend(self.notes.iter().map(|note| {
            card([text(&note.text), button("Delete").on_click(Msg::Delete(note.id))])
        }));
        body.push(button("Refresh").on_click(Msg::Refresh));
        screen("My notes", body)
            .subtitle(format!("Account: {}", session.name))
            .action(Icon::Logout, "Sign out", Msg::SignOut)
    }
}

impl App for Notebook {
    type Msg = Msg;

    fn start(&mut self, ctx: &mut Ctx<Msg>) {
        self.load_notes(ctx);
    }

    fn update(&mut self, msg: Msg, ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Name(text) => self.name = text,
            Msg::Password(text) => self.password = text,
            Msg::SignIn => self.enter("/sign-in", ctx),
            Msg::SignUp => self.enter("/sign-up", ctx),
            Msg::SignedIn(result) => {
                self.waiting = false;
                match result {
                    Ok(session) => {
                        *self = Notebook { session: Some(session), ..Notebook::default() };
                        self.load_notes(ctx);
                    }
                    Err(e) => self.fail(e),
                }
            }
            Msg::SignOut => {
                if let Some(session) = &self.session {
                    let request = Request::post(format!("{SERVER}/sign-out")).bearer(&session.token);
                    ctx.send(request, |_| Msg::Ignore);
                }
                *self = Notebook::default();
            }
            Msg::Refresh => {
                self.error = None;
                self.load_notes(ctx);
            }
            Msg::Notes(result) => {
                self.waiting = false;
                match result {
                    Ok(notes) => self.notes = notes,
                    Err(e) => self.fail(e),
                }
            }
            Msg::Write(text) => self.draft = text,
            Msg::Add => {
                let text = self.draft.trim().to_string();
                if let (Some(session), false, false) = (&self.session, text.is_empty(), self.waiting) {
                    let request = Request::post(format!("{SERVER}/notes"))
                        .bearer(&session.token)
                        .json(&NewNote { text });
                    ctx.send(request, |r| Msg::Added(r.json()));
                    self.waiting = true;
                    self.error = None;
                }
            }
            Msg::Added(result) => {
                self.waiting = false;
                match result {
                    Ok(note) => {
                        self.notes.insert(0, note);
                        self.draft.clear();
                    }
                    Err(e) => self.fail(e),
                }
            }
            Msg::Delete(id) => {
                if let Some(session) = &self.session {
                    let request = Request::delete(format!("{SERVER}/notes/{id}")).bearer(&session.token);
                    ctx.send(request, move |r: Response| Msg::Deleted(id, r.text()));
                }
            }
            Msg::Deleted(id, result) => match result {
                Ok(_) => self.notes.retain(|n| n.id != id),
                Err(e) => self.fail(e),
            },
            Msg::Ignore => {}
        }
    }

    fn view(&self) -> Widget<Msg> {
        match &self.session {
            Some(session) => self.notes_page(session),
            None => self.sign_in_page(),
        }
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&self.session).ok()
    }

    fn load(&mut self, saved: &str) {
        self.session = serde_json::from_str(saved).unwrap_or_default();
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette {
                background: Color(0xf3f5fb),
                surface: Color(0xffffff),
                text: Color(0x131a2e),
                accent: Color(0x1d3a8a),
                on_accent: Color(0xffffff),
            },
            dark: Palette {
                background: Color(0x0c1120),
                surface: Color(0x182036),
                text: Color(0xeef1fa),
                accent: Color(0xa3bcff),
                on_accent: Color(0x0a1b4d),
            },
            radius: 18,
            font: Font::Sans,
        }
    }
}

export_app!(Notebook);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_in_then_loses_the_session() {
        let (mut app, mut ctx) = (Notebook::default(), Ctx::default());
        app.update(Msg::Name("Awa".into()), &mut ctx);
        app.update(Msg::Password("longpassword".into()), &mut ctx);
        app.update(Msg::SignIn, &mut ctx);
        let (request, msg) = ctx.answer(Response::new(200, r#"{"name":"Awa","token":"abc"}"#));
        assert!(request.url.ends_with("/sign-in"));
        app.update(msg, &mut ctx);
        assert!(app.password.is_empty());
        let (request, msg) = ctx.answer(Response::new(200, r#"[{"id":1,"text":"Bread"}]"#));
        assert_eq!(request.headers[0].1, "Bearer abc");
        app.update(msg, &mut ctx);
        assert_eq!(app.notes.len(), 1);
        app.update(Msg::Refresh, &mut ctx);
        let (_, msg) = ctx.answer(Response::new(401, ""));
        app.update(msg, &mut ctx);
        assert!(app.session.is_none() && app.error.is_some());
    }
}
