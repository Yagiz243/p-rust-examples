//! What the app and the server exchange. Both use this same code:
//! if a field changes, the compiler shows every place to fix.
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct NewNote {
    pub text: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: i64,
    pub text: String,
}
