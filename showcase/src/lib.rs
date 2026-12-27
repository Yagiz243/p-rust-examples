//! Showcase: the components of a social feed. The feed can be swiped, videos start by themselves,
//! stories move on, inbox quote each other.
use p_rust::*;

/// Where the images are. `SHOWCASE=http://localhost:3088` takes them from your computer.
const IMAGES: &str = match option_env!("SHOWCASE") {
    Some(address) => address,
    None => "https://raw.githubusercontent.com/Yagiz243/p-rust-examples/main/showcase/images",
};

const HEART: Icon = Icon::Path("~M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5");
const DOTS: Icon = Icon::Path("M5 10a2 2 0 1 0 0 4 2 2 0 0 0 0-4zm7 0a2 2 0 1 0 0 4 2 2 0 0 0 0-4zm7 0a2 2 0 1 0 0 4 2 2 0 0 0 0-4z");
const PEOPLE: [&str; 5] = ["Awa Decor", "Studio Baobab", "Naima Photo", "Uncle's Kitchen", "DJ Kasai"];
const PLACES: [(f64, f64); 5] = [(-4.325, 15.322), (-4.35, 15.27), (-4.31, 15.29), (-4.39, 15.31), (-4.34, 15.35)];

#[derive(Default)]
pub struct Showcase {
    page: usize,
    section: usize,
    liked: Vec<usize>,
    open: Option<Opened>,
    options: bool,
    notice: String,
    day: Option<usize>,
    place: usize,
    draft: String,
    quoting: bool,
    sent: Vec<String>,
    file: String,
    deleting: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Opened {
    Story(usize),
    Conversation,
    Post(usize),
}

#[derive(Clone)]
pub enum Msg {
    Page(usize),
    Section(usize),
    Like(usize),
    Story(Option<usize>),
    Post(usize),
    Conversation,
    Back,
    Options(bool),
    Notice(&'static str),
    Clear,
    Day(usize),
    Place(usize),
    Draft(String),
    Quote(bool),
    Send,
    PickFile,
    Picked(Result<device::Media, device::Error>),
    AskDelete(bool),
    Refresh,
}

fn image(n: usize) -> String {
    format!("{IMAGES}/{}.jpg", n % 6 + 1)
}

impl App for Showcase {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Page(n) => self.page = n,
            Msg::Section(n) => self.section = n,
            Msg::Like(n) => match self.liked.iter().position(|a| *a == n) {
                Some(i) => {
                    self.liked.remove(i);
                }
                None => self.liked.push(n),
            },
            Msg::Story(n) => self.open = n.filter(|n| *n < PEOPLE.len()).map(Opened::Story),
            Msg::Post(n) => self.open = Some(Opened::Post(n)),
            Msg::Conversation => self.open = Some(Opened::Conversation),
            Msg::Back => self.open = None,
            Msg::Options(yes) => self.options = yes,
            Msg::Notice(draft) => {
                self.options = false;
                self.notice = draft.into();
                ctx.after(2500, Msg::Clear);
            }
            Msg::Clear => self.notice.clear(),
            Msg::Day(n) => self.day = Some(n),
            Msg::Place(n) => self.place = n,
            Msg::Draft(draft) => self.draft = draft,
            Msg::Quote(yes) => {
                self.quoting = yes;
                self.options = false;
            }
            Msg::Send => {
                if !self.draft.trim().is_empty() {
                    self.sent.push(std::mem::take(&mut self.draft));
                }
            }
            Msg::PickFile => {
                self.options = false;
                ctx.pick_file(Msg::Picked);
            }
            Msg::Picked(Ok(document)) => self.file = document.name,
            Msg::Picked(Err(_)) => {}
            Msg::AskDelete(yes) => self.deleting = yes,
            Msg::Refresh => {}
        }
    }

    fn view(&self) -> Widget<Msg> {
        let page = match self.open {
            Some(Opened::Story(n)) => return self.story(n),
            Some(Opened::Conversation) => return self.conversation(),
            Some(Opened::Post(n)) => screen("Post", [self.post(n)]).on_back(Msg::Back),
            None => match self.page {
                0 => self.feed(),
                1 => self.map_page(),
                2 => self.inbox(),
                _ => self.profile(),
            },
        };
        let names = [("Home", Icon::Home), ("Map", Icon::Place), ("Messages", Icon::Chat), ("Profile", Icon::Person)];
        let sections = names.into_iter().enumerate().map(|(i, (name, icon))| {
            let t = tab(name, icon, self.page == i && self.open.is_none(), Msg::Page(i));
            if i == 2 { t.badge(2) } else { t }
        });
        let page = page.tabs(sections.collect::<Vec<_>>());
        let page = if self.notice.is_empty() { page } else { page.notice(&self.notice) };
        if self.options { page.sheet(self.menu(), Msg::Options(false)) } else { page }
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette { background: Color(0xf4f6f3), surface: Color(0xffffff), text: Color(0x18231f), accent: Color(0x2f5d50), on_accent: Color(0xffffff) },
            dark: Palette { background: Color(0x101614), surface: Color(0x19211e), text: Color(0xf1f5f2), accent: Color(0x8fd0b8), on_accent: Color(0x10211b) },
            radius: 20,
            font: Font::Sans,
        }
    }

    fn look(&self) -> Look {
        Look { pill: true, glass: true, outline: true, compact: true, button: Some((Color(0x2f7a65), Color(0xffffff))), ..Default::default() }
    }
}

impl Showcase {
    fn feed(&self) -> Widget<Msg> {
        let names = ["Feed", "Videos", "Gallery", "Calendar"];
        // One word, `swipe`, and the page can be swiped from tab to tab.
        let sections = chips(names.iter().enumerate().map(|(i, n)| chip(n, self.section == i, Msg::Section(i))).collect::<Vec<_>>()).lines().swipe();
        let mut body = vec![sections];
        match self.section {
            0 => {
                let circle = |(i, name): (usize, &&str)| {
                    let photo = photo_at(if i == 3 { String::new() } else { image(i) }).size(60).round().fallback(name).ring(i != 2);
                    column([photo.on_click(Msg::Story(Some(i))), text(name).style(Style::Caption).center().small().one_line()])
                };
                body.push(strip(74, PEOPLE.iter().enumerate().map(circle).collect::<Vec<_>>()));
                for n in 0..5 {
                    body.push(self.post(n));
                    body.push(divider());
                }
            }
            1 => {
                let clip = |(n, src): (usize, &str)| {
                    reel(format!("{IMAGES}/{src}.mp4"))
                        .with([text(PEOPLE[n]).style(Style::Heading).verified(true), text("One video per screen, the sound at the top right.").max_lines(2)])
                        .on_double(Msg::Like(10 + n))
                        .action(HEART, "128", self.liked.contains(&(10 + n)), Msg::Like(10 + n))
                        .action(DOTS, "More", false, Msg::Options(true))
                };
                body.push(reels(["one", "two"].into_iter().enumerate().map(clip).collect::<Vec<_>>()));
            }
            2 => body.push(grid((0..9).map(|n| photo_at(image(n)).ratio(1.0, 1.0).on_click(Msg::Post(n % 5))).collect::<Vec<_>>()).columns(3).tight()),
            _ => {
                let days = (0..31).map(|n| match n {
                    n if self.day == Some(n) => (DayLook::Selected, Some(Msg::Day(n))),
                    0..=8 => (DayLook::Past, None),
                    12 | 13 | 20 => (DayLook::Closed, None),
                    n if n % 3 == 0 => (DayLook::Free, Some(Msg::Day(n))),
                    _ => (DayLook::Plain, Some(Msg::Day(n))),
                });
                body.push(card([calendar("January 2027", 4, days).arrows(None, Some(Msg::Notice("Next month")))]));
                body.push(card([
                    text("Page views").style(Style::Heading),
                    curve([3.0, 5.0, 4.0, 9.0, 12.0, 10.0, 18.0, 16.0, 24.0], "1 Dec", "31 Dec"),
                ]));
            }
        }
        let header = vec![text("Showcase"), icon_button(Icon::Bell, "Notifications").plain().dot(3).on_click(Msg::Notice("Nothing new"))];
        let page = screen("Home", body).header(header).on_refresh(Msg::Refresh);
        // Among the videos, the round button would hide the actions.
        if self.section == 1 { page } else { page.floating(Icon::Add, "Create", Msg::Options(true)) }
    }

    fn post(&self, n: usize) -> Widget<Msg> {
        let liked = self.liked.contains(&n);
        let badges = [Color(0xb8892a), Color(0x1d8fe0), Color(0x7a4fd0)].into_iter().take(n % 4);
        let header = row([
            photo_at(image(n)).size(40).round().fallback(PEOPLE[n]),
            column([text(PEOPLE[n]).style(Style::Heading).one_line().badges(badges), text("Kinshasa, 2 h ago").style(Style::Caption)]),
            button("Follow").small().plain().accent().on_click(Msg::Notice("You follow this page")),
            icon_button(DOTS, "More").small().plain().on_click(Msg::Options(true)),
        ]);
        let media = match n {
            1 => video(format!("{IMAGES}/one.mp4")).ratio(4.0, 5.0).quiet().on_click(Msg::Section(1)).on_double(Msg::Like(n)),
            2 => strip(0, (0..3).map(|i| photo_at(image(n + i)).ratio(4.0, 5.0)).collect::<Vec<_>>()).paged(),
            _ => photo_at(image(n + 2)).ratio(4.0, 5.0).on_click(Msg::Post(n)).on_double(Msg::Like(n)),
        };
        card([
            header,
            media,
            row([
                icon_button(HEART, "Like").plain().small().count(if liked { "129" } else { "128" }).active(liked).on_click(Msg::Like(n)),
                icon_button(Icon::Chat, "Comment").plain().small().count("12").on_click(Msg::Post(n)),
            ]),
            text("A day of work, and the hall is ready.").max_lines(2).on_click(Msg::Post(n)),
            people((0..3).map(|i| (Some(image(i)), PEOPLE[i].to_string())), "with Awa, Studio Baobab and 1 other").on_click(Msg::Notice("Three people")),
        ])
        .flat()
    }

    fn story(&self, n: usize) -> Widget<Msg> {
        let previous = Msg::Story(Some(n.saturating_sub(1)));
        let page = StoryPage {
            count: PEOPLE.len(),
            index: n,
            seconds: 5.0,
            photo: (n != 2).then(|| image(n)),
            video: None,
            text: if n == 2 { "A story with only text.".into() } else { "Behind the scenes today".into() },
            background: Color(0x2f5d50),
            next: Msg::Story(Some(n + 1)),
            previous: previous,
            top: vec![row([
                photo_at(image(n)).size(36).round().fallback(PEOPLE[n]),
                text(PEOPLE[n]).style(Style::Heading).one_line(),
                icon_button(Icon::Close, "Close").plain().on_click(Msg::Back),
            ])],
            bottom: vec![],
        };
        screen("Story", [story(page)]).on_back(Msg::Back)
    }

    fn map_page(&self) -> Widget<Msg> {
        let points = PEOPLE.iter().zip(PLACES).enumerate().map(|(i, (name, (lat, lon)))| pin(lat, lon, name, self.place == i, Msg::Place(i)));
        let filters = ["All", "Photo", "Music", "Decoration", "Food"].iter().enumerate();
        screen(
            "Map",
            [
                search_bar("What are you looking for?", "Kinshasa, any date").on_click(Msg::Notice("Search")),
                chips(filters.map(|(i, n)| chip(n, i == 0, Msg::Notice("Filter"))).collect::<Vec<_>>()),
                pin_map(points.collect::<Vec<_>>()).height(360),
                text(PEOPLE[self.place]).style(Style::Heading).verified(true),
            ],
        )
    }

    fn inbox(&self) -> Widget<Msg> {
        let line = |(i, name): (usize, &&str)| {
            card([row([
                photo_at(image(i)).size(48).round().fallback(name),
                column([text(name).style(Style::Heading).one_line(), text("You: see you on Saturday!").style(Style::Caption).one_line()]),
                tag(if i == 0 { "2" } else { "read" }),
            ])])
            .flat()
            .on_click(Msg::Conversation)
        };
        screen("Messages", PEOPLE.iter().enumerate().map(line).collect::<Vec<_>>())
    }

    fn conversation(&self) -> Widget<Msg> {
        let time = now() - 3600;
        let mut body = vec![
            bubble("Hello everyone, where do we meet?", false).at(time).from("Awa", Some(&image(0)), true, false),
            bubble("In front of the hall, at 2 pm.", false).at(time).from("Awa", Some(&image(0)), false, true),
            bubble("Perfect, I'll bring the flowers.", true).at(time).status(3).quote("Awa", "In front of the hall, at 2 pm.").note("edited").on_long(Msg::Options(true)),
            bubble("Message deleted", false).at(time).from("Kasai", None, true, true).faded(),
            bubble("And the music?", true).at(time).status(2).highlight(true).on_long(Msg::Options(true)),
        ];
        body.extend(self.sent.iter().map(|t| bubble(t, true).at(now()).status(1)));
        let mut footer = Vec::new();
        if self.quoting {
            footer.push(row([text("Reply to Awa").style(Style::Caption), icon_button(Icon::Close, "Cancel").small().plain().on_click(Msg::Quote(false))]));
        }
        footer.push(row([
            icon_button(Icon::Add, "Attach").on_click(Msg::Options(true)),
            text_field("", &self.draft).placeholder("Message").on_input(Msg::Draft).on_submit(Msg::Send),
            icon_button(Icon::Send, "Send").primary().on_click(Msg::Send),
        ]));
        let page = screen("Saturday team", body).subtitle("Awa is typing…").on_back(Msg::Back).footer(footer).stick_to_bottom();
        if self.options { page.sheet(self.menu(), Msg::Options(false)) } else { page }
    }

    fn profile(&self) -> Widget<Msg> {
        let mut body = vec![
            banner(Some(&image(3)), Some(&image(0)), PEOPLE[0]),
            text(PEOPLE[0]).style(Style::Title).badges([Color(0xb8892a), Color(0x1d8fe0)]),
            text("Decoration and flowers").style(Style::Caption).eyebrow(),
            wrap([
                tag("Certified").tint(Color(0xb8892a)),
                tag("Identity checked").tint(Color(0x1d8fe0)),
                tag("Replies within 1 h"),
                button("Share").small().on_click(Msg::Notice("Link copied")),
                button("Reviews").small().solid().on_click(Msg::Notice("4.8 out of 5")),
            ]),
            button("Book").primary().icon(Icon::Receipt).on_click(Msg::Notice("Request sent")),
            grid([
                card([text("128").style(Style::Heading), text("followers").style(Style::Caption)]).chosen(),
                card([text("42").style(Style::Heading), text("successful events since 2019").style(Style::Caption)]),
            ]),
            grid((0..4).map(|n| photo_at(image(n + 1)).ratio(3.0, 4.0).overlay("Wedding", "12 photos").label("Album").favorite(self.liked.contains(&(20 + n)), Msg::Like(20 + n))).collect::<Vec<_>>()),
            menu_item(Icon::Settings, "Settings", "").on_click(Msg::Notice("Settings")),
            menu_item(Icon::Delete, "Delete the page", "").on_click(Msg::AskDelete(true)),
        ];
        if !self.file.is_empty() {
            body.push(pair("Document", &self.file));
        }
        let page = screen("Profile", body);
        if !self.deleting {
            return page;
        }
        page.dialog(dialog("Delete the page?", "It will not come back.", ("Delete", Msg::AskDelete(false)), ("Cancel", Msg::AskDelete(false))))
    }

    fn menu(&self) -> Vec<Widget<Msg>> {
        vec![
            menu_item(Icon::Send, "Reply", "").on_click(Msg::Quote(true)),
            menu_item(Icon::Receipt, "Pick a document", "").on_click(Msg::PickFile),
            menu_item(Icon::Delete, "Report", "").on_click(Msg::Notice("Thanks, it is reported")),
        ]
    }
}

export_app!(Showcase);
