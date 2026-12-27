//! Accounts and sessions for the example servers.
use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::extract::{FromRequestParts, State};
use axum::http::{header, request::Parts, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use accounts_types::{Credentials, Session};
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex};

pub type Db = Arc<Mutex<Connection>>;

/// An error: the HTTP status and the sentence the app will show.
pub struct Failure(pub StatusCode, pub &'static str);

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (self.0, self.1).into_response()
    }
}

impl From<rusqlite::Error> for Failure {
    fn from(e: rusqlite::Error) -> Self {
        eprintln!("database: {e}");
        Failure(StatusCode::INTERNAL_SERVER_ERROR, "The server had a problem.")
    }
}

const REFUSED: Failure = Failure(StatusCode::UNAUTHORIZED, "Wrong name or password.");

/// Opens the database. `tables` creates those of the app.
pub fn open(path: &str, tables: &str) -> rusqlite::Result<Db> {
    let db = Connection::open(path)?;
    db.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS accounts (
             id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE, password TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS sessions (
             digest BLOB PRIMARY KEY, account INTEGER NOT NULL REFERENCES accounts(id),
             expire INTEGER NOT NULL);",
    )?;
    db.execute_batch(tables)?;
    Ok(Arc::new(Mutex::new(db)))
}

/// The database only keeps a digest of the tokens: a stolen copy cannot be used to sign in.
fn digest(token: &str) -> Vec<u8> {
    Sha256::digest(token).to_vec()
}

fn create_session(db: &Db, account: i64, name: String) -> Result<Json<Session>, Failure> {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let token: String = bytes.iter().map(|o| format!("{o:02x}")).collect();
    db.lock().unwrap().execute(
        "INSERT INTO sessions VALUES (?1, ?2, unixepoch() + 30 * 86400)",
        params![digest(&token), account],
    )?;
    Ok(Json(Session { name, token }))
}

/// The signed-in account, found with the token of the request.
pub struct Account {
    pub id: i64,
    pub name: String,
    digest: Vec<u8>,
}

impl FromRequestParts<Db> for Account {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, db: &Db) -> Result<Self, Failure> {
        let refused = Failure(StatusCode::UNAUTHORIZED, "Sign in first.");
        let header = parts.headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok());
        let Some(token) = header.and_then(|v| v.strip_prefix("Bearer ")) else {
            return Err(refused);
        };
        Account::from_token(db, token)?.ok_or(refused)
    }
}

impl Account {
    pub fn from_token(db: &Db, token: &str) -> Result<Option<Self>, Failure> {
        let digest = digest(token);
        let found = db
            .lock()
            .unwrap()
            .query_row(
                "SELECT id, name FROM sessions JOIN accounts ON accounts.id = account
                 WHERE digest = ?1 AND expire > unixepoch()",
                [&digest],
                |l| Ok((l.get(0)?, l.get(1)?)),
            )
            .optional()?;
        Ok(found.map(|(id, name)| Account { id, name, digest }))
    }
}

async fn sign_up(State(db): State<Db>, Json(i): Json<Credentials>) -> Result<Json<Session>, Failure> {
    let name = i.name.trim().to_string();
    if name.is_empty() || name.chars().count() > 40 {
        return Err(Failure(StatusCode::BAD_REQUEST, "Write a name of 40 characters at most."));
    }
    if !(8..=200).contains(&i.password.chars().count()) {
        return Err(Failure(StatusCode::BAD_REQUEST, "Choose a password of 8 characters or more."));
    }
    // Argon2 is slow on purpose: run it away from the threads that answer requests.
    let hash = tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default().hash_password(i.password.as_bytes(), &salt).map(|h| h.to_string())
    })
    .await;
    let Ok(Ok(hash)) = hash else {
        return Err(Failure(StatusCode::INTERNAL_SERVER_ERROR, "The server had a problem."));
    };
    let id = {
        let db = db.lock().unwrap();
        let added = db.execute(
            "INSERT OR IGNORE INTO accounts (name, password) VALUES (?1, ?2)",
            params![name, hash],
        )?;
        if added == 0 {
            return Err(Failure(StatusCode::CONFLICT, "This name is already taken."));
        }
        db.last_insert_rowid()
    };
    create_session(&db, id, name)
}

async fn sign_in(State(db): State<Db>, Json(i): Json<Credentials>) -> Result<Json<Session>, Failure> {
    let account: Option<(i64, String, String)> = db
        .lock()
        .unwrap()
        .query_row(
            "SELECT id, name, password FROM accounts WHERE name = ?1",
            [i.name.trim()],
            |l| Ok((l.get(0)?, l.get(1)?, l.get(2)?)),
        )
        .optional()?;
    let Some((id, name, hash)) = account else {
        return Err(REFUSED);
    };
    let correct = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash)
            .is_ok_and(|h| Argon2::default().verify_password(i.password.as_bytes(), &h).is_ok())
    })
    .await
    .unwrap_or(false);
    if !correct {
        return Err(REFUSED);
    }
    create_session(&db, id, name)
}

async fn sign_out(State(db): State<Db>, account: Account) -> Result<StatusCode, Failure> {
    db.lock().unwrap().execute("DELETE FROM sessions WHERE digest = ?1", [account.digest])?;
    Ok(StatusCode::NO_CONTENT)
}

/// `/sign-up`, `/sign-in` et `/sign-out`.
pub fn routes() -> Router<Db> {
    Router::new()
        .route("/sign-up", post(sign_up))
        .route("/sign-in", post(sign_in))
        .route("/sign-out", post(sign_out))
}
