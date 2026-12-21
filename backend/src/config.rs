use std::path::PathBuf;
use tracing::warn;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct Config {
    pub bind_addr: String,
    pub data_dir: PathBuf,
    pub static_dir: PathBuf,
    pub admin_username: String,
    pub admin_password: Option<String>,
    pub jwt_secret: String,
    pub jwt_ttl_hours: u64,
    pub max_upload_bytes: usize,
    pub cors_origin: Option<String>,
    pub worker_threads: usize,
}

impl Config {
    pub fn from_env() -> Self {
        let bind_addr = env_or("BIND_ADDR", "0.0.0.0:3000");
        let data_dir = PathBuf::from(env_or("DATA_DIR", "./data"));
        let static_dir = PathBuf::from(env_or("STATIC_DIR", "./static"));
        let admin_username = env_or("ADMIN_USERNAME", "admin");
        let admin_password = std::env::var("ADMIN_PASSWORD")
            .ok()
            .filter(|s| !s.is_empty());

        if admin_password.is_none() {
            warn!("ADMIN_PASSWORD is not set; admin login is disabled");
        }

        let jwt_secret = match std::env::var("JWT_SECRET").ok().filter(|s| !s.is_empty()) {
            Some(secret) => secret,
            None => {
                warn!("JWT_SECRET is not set; generating ephemeral random secret (tokens reset on restart)");
                format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
            }
        };

        let jwt_ttl_hours = std::env::var("JWT_TTL_HOURS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .filter(|&v| v > 0)
            .unwrap_or(168);

        let max_upload_mb = std::env::var("MAX_UPLOAD_MB")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|&v| v > 0)
            .unwrap_or(10);

        let cors_origin = std::env::var("CORS_ORIGIN")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let worker_threads = std::env::var("TOKIO_WORKER_THREADS")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|&v| v > 0)
            .unwrap_or(2);

        Self {
            bind_addr,
            data_dir,
            static_dir,
            admin_username,
            admin_password,
            jwt_secret,
            jwt_ttl_hours,
            max_upload_bytes: max_upload_mb.saturating_mul(1024 * 1024),
            cors_origin,
            worker_threads,
        }
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("spectra.sqlite")
    }

    pub fn images_dir(&self) -> PathBuf {
        self.data_dir.join("images")
    }
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key)
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| default.to_string())
}
