use axum_login::AuthUser;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i32,
    pub nickname: String,
    pub email: String,
}

impl AuthUser for User {
    type Id = i32;

    fn id(&self) -> Self::Id {
        self.id
    }

    /// This hash is stored in the session. If the user's password changes,
    /// you should return a different hash here to invalidate old sessions
    /// (forcing a re-login). Returning an empty slice means sessions never
    /// expire due to credential changes.
    fn session_auth_hash(&self) -> &[u8] {
        &[]
    }
}
