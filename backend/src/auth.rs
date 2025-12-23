use crate::state::State;
use axum_login::{AuthnBackend, AuthUser, UserId};
use serde::{Deserialize, Serialize};
use std::sync::Arc;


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


#[derive(Clone, Debug)]
pub struct Credentials {
    pub email: String,
    pub password: String,
}


#[derive(Clone)]
pub struct Backend {
    pub state: Arc<State>,
}


impl AuthnBackend for Backend {
    type User = User;
    type Credentials = Credentials;
    type Error = tokio_postgres::Error;

    /// 1. AUTHENTICATION: This is called manually during the 'login' route.
    /// It verifies that the provided credentials (email/pass) match the DB records.
    async fn authenticate(
        &self,
        creds: Self::Credentials,
    ) -> Result<Option<Self::User>, Self::Error> {

        let user_data = self.state.db.get_user_for_login(&creds.email).await?;

        if let Some((user, password_hash)) = user_data {
            if creds.password == password_hash {
                return Ok(Some(user));
            }
        }
        
        Ok(None)
    }
    
    /// 2. SESSION IDENTIFICATION: This is called automatically by the middleware 
    /// on EVERY request after the user has logged in. 
    /// It extracts the User ID from the session cookie and fetches the user from the DB.
    async fn get_user(&self, user_id: &UserId<Self>) -> Result<Option<Self::User>, Self::Error> {
        self.state.db.get_user_by_id(*user_id).await
    }
}