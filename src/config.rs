use alloy::primitives::Address;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub log_level: String,
    pub rpc_url: String,
    pub private_key: String,
    pub alert_only: Option<AlertOnlyConfig>,
    pub deposit_info: DepositInfoConfig,
    pub price_oracle: PriceOracleConfig,
    pub notifications: TelegramConfig,
    pub error_notifications: Option<TelegramConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AlertOnlyConfig {
    pub min_deposit_tokens: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DepositInfoConfig {
    pub pool_address: Address,
    pub min_deposit_tokens: String,
    pub shares_slippage_bps: u32,
    pub fee_settings: FeeSettings,
}

#[derive(Debug, Deserialize, Clone)]
pub struct FeeSettings {
    pub min_fee_tokens: String,
    pub max_fee_tokens: String,
    pub fee_deposit_bps: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct PriceOracleConfig {
    pub symbol: String,
    pub drop_threshold_rate: f32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct TelegramConfig {
    pub bot_token: String,
    pub chat_id: String,
    pub message_prefix: String,
}

impl Config {
    pub fn from_file(path: &PathBuf) -> Config {
        let config_str = std::fs::read_to_string(path).expect("Failed to read config file");
        toml::from_str(&config_str).expect("Failed to parse config file")
    }
}
