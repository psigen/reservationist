use std::path::Path;

use figment::{
    Figment,
    providers::{Env, Format, Serialized, Toml},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AppConfig {
    pub grpc_bind_host: String,
    pub grpc_bind_port: u16,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            grpc_bind_host: "127.0.0.1".to_string(),
            grpc_bind_port: 50051,
        }
    }
}

impl AppConfig {
    pub fn load() -> Result<Self, figment::Error> {
        let config_file = std::env::var("RESERVATIONIST_CONFIG_FILE")
            .unwrap_or_else(|_| "reservationist.toml".to_string());

        let mut figment = Figment::from(Serialized::defaults(Self::default()));
        if Path::new(&config_file).exists() {
            figment = figment.merge(Toml::file(&config_file));
        }

        figment
            .merge(Env::prefixed("RESERVATIONIST_"))
            .extract::<Self>()
    }
}
