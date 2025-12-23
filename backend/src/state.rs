use crate::conf::Config;
use crate::db::Db;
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
