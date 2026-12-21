pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod formula;
pub mod routes;

use config::Config;
use db::DbPool;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub pool: DbPool,
}
