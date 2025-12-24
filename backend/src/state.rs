use crate::auth::User;
use crate::conf::Config;
use crate::db::Db;
use crate::traits::db_traits::DBTraits;
use axum_login::{AuthnBackend, UserId};
use std::sync::Arc;
use tokio_postgres::Error;

pub struct State {
    pub config: Config,
    pub db: Db,
}

impl State {
    pub async fn new() -> Result<Self, Error> {
        let conf = Config::new().unwrap();
        let db = Db::new(&conf.db_config).await?;
        db.init().await?;
        Ok(Self { config: conf, db })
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
