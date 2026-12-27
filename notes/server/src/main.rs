//! The notes server, with an SQLite database.
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get};
use axum::{Json, Router};
use notes_types::{Note, NewNote};
use accounts::{open, Db, Account, Failure};
use rusqlite::params;
use tower_http::cors::CorsLayer;

const TABLES: &str = "CREATE TABLE IF NOT EXISTS notes (
    id INTEGER PRIMARY KEY, account INTEGER NOT NULL REFERENCES accounts(id), text TEXT NOT NULL);";

async fn list(State(db): State<Db>, account: Account) -> Result<Json<Vec<Note>>, Failure> {
    let db = db.lock().unwrap();
    let mut request = db.prepare("SELECT id, text FROM notes WHERE account = ?1 ORDER BY id DESC")?;
    let notes = request
        .query_map([account.id], |l| Ok(Note { id: l.get(0)?, text: l.get(1)? }))?
        .collect::<Result<_, _>>()?;
    Ok(Json(notes))
}

async fn add(
    State(db): State<Db>,
    account: Account,
    Json(note): Json<NewNote>,
) -> Result<Json<Note>, Failure> {
    let text = note.text.trim().to_string();
    if text.is_empty() || text.chars().count() > 2000 {
        return Err(Failure(StatusCode::BAD_REQUEST, "Write a note of 2000 characters at most."));
    }
    let db = db.lock().unwrap();
    db.execute("INSERT INTO notes (account, text) VALUES (?1, ?2)", params![account.id, text])?;
    Ok(Json(Note { id: db.last_insert_rowid(), text }))
}

async fn remove(State(db): State<Db>, account: Account, Path(id): Path<i64>) -> Result<StatusCode, Failure> {
    // The condition on the account protects other people's notes.
    db.lock()
        .unwrap()
        .execute("DELETE FROM notes WHERE id = ?1 AND account = ?2", params![id, account.id])?;
    Ok(StatusCode::NO_CONTENT)
}

fn routes(db: Db) -> Router {
    Router::new()
        .merge(accounts::routes())
        .route("/notes", get(list).post(add))
        .route("/notes/{id}", delete(remove))
        // Lets the web version call the server. Access depends on the token, not on cookies.
        .layer(CorsLayer::permissive())
        .with_state(db)
}

#[tokio::main]
async fn main() {
    let path = std::env::var("NOTES_DB").unwrap_or_else(|_| "notes.db".into());
    let address = std::env::var("NOTES_ADDRESS").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let db = open(&path, TABLES).expect("cannot open the database");
    let listener = tokio::net::TcpListener::bind(&address).await.expect("address already in use?");
    println!("Notes server: http://{address}");
    axum::serve(listener, routes(db)).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::Request;
    use accounts_types::Session;
    use tower::ServiceExt;

    async fn call(app: &Router, method: &str, path: &str, token: &str, body: &str) -> (u16, String) {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header("Authorization", format!("Bearer {token}"))
            .header("Content-Type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    async fn account(app: &Router, name: &str) -> String {
        let body = format!(r#"{{"name":"{name}","password":"longpassword"}}"#);
        let (status, text) = call(app, "POST", "/sign-up", "", &body).await;
        assert_eq!(status, 200);
        serde_json::from_str::<Session>(&text).unwrap().token
    }

    #[tokio::test]
    async fn everyone_sees_only_their_notes() {
        let app = routes(open(":memory:", TABLES).unwrap());
        let (awa, ben) = (account(&app, "Awa").await, account(&app, "Ben").await);
        assert_eq!(call(&app, "POST", "/notes", &awa, r#"{"text":"Bread"}"#).await.0, 200);
        assert_eq!(call(&app, "GET", "/notes", &ben, "").await.1, "[]");
        call(&app, "DELETE", "/notes/1", &ben, "").await;
        assert!(call(&app, "GET", "/notes", &awa, "").await.1.contains("Bread"));
        call(&app, "DELETE", "/notes/1", &awa, "").await;
        assert_eq!(call(&app, "GET", "/notes", &awa, "").await.1, "[]");
        call(&app, "POST", "/sign-out", &awa, "").await;
        assert_eq!(call(&app, "GET", "/notes", &awa, "").await.0, 401);
    }

    #[tokio::test]
    async fn refuses_bad_credentials() {
        let app = routes(open(":memory:", TABLES).unwrap());
        account(&app, "Awa").await;
        let attempt = |name: &str, password: &str| format!(r#"{{"name":"{name}","password":"{password}"}}"#);
        assert_eq!(call(&app, "POST", "/sign-in", "", &attempt("Awa", "longpassword")).await.0, 200);
        assert_eq!(call(&app, "POST", "/sign-in", "", &attempt("Awa", "something else")).await.0, 401);
        assert_eq!(call(&app, "POST", "/sign-in", "", &attempt("Nobody", "longpassword")).await.0, 401);
        assert_eq!(call(&app, "POST", "/sign-up", "", &attempt("awa", "longpassword")).await.0, 409);
        assert_eq!(call(&app, "POST", "/sign-up", "", &attempt("Zoe", "short")).await.0, 400);
        assert_eq!(call(&app, "GET", "/notes", "wrong", "").await.0, 401);
    }
}
