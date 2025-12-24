use crate::auth::User;
use crate::conf;
use tokio_postgres::Error;

pub trait DBTraits: Sized {
    fn new(conf: &conf::DbConfig) -> impl Future<Output = Result<Self, Error>> + Send;

    fn init(&self) -> impl Future<Output = Result<(), Error>> + Send;

    fn create_user(
        &self,
        email: &str,
        password: &str,
        nickname: &str,
    ) -> impl Future<Output = Result<i32, Error>> + Send;

    fn get_user_for_login(
        &self,
        email: &str,
    ) -> impl Future<Output = Result<Option<(User, String)>, Error>> + Send;

    fn get_user_by_id(&self, id: i32) -> impl Future<Output = Result<Option<User>, Error>> + Send;

    fn check_exists(&self, email: &str) -> impl Future<Output = Result<bool, Error>> + Send;
}
