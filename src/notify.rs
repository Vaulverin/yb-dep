use crate::config::TelegramConfig;
use alloy::transports::http::reqwest;
use tracing::error;

pub struct NotifyService {
    cfg: TelegramConfig,
    err_cfg: Option<TelegramConfig>,
    http_client: reqwest::Client,
}

impl NotifyService {
    pub fn new(cfg: TelegramConfig, err_cfg: Option<TelegramConfig>) -> NotifyService {
        NotifyService {
            cfg,
            err_cfg,
            http_client: reqwest::Client::new(),
        }
    }

    pub async fn send_alert(&self, message: String) {
        self.send(&self.cfg, message).await;
    }

    pub async fn send_error(&self, message: String) {
        if let Some(err_cfg) = &self.err_cfg {
            self.send(err_cfg, message).await
        } else {
            self.send(&self.cfg, message).await
        };
    }

    async fn send(&self, cfg: &TelegramConfig, message: String) {
        let full_message = format!("{}{}", cfg.message_prefix, message);
        let url = format!("https://api.telegram.org/bot{}/sendMessage", cfg.bot_token);

        let params = [
            ("chat_id", cfg.chat_id.as_str()),
            ("text", full_message.as_str()),
        ];

        let resp = self.http_client.post(&url).form(&params).send().await;

        let resp = match resp {
            Ok(r) => r,
            Err(e) => {
                error!("Failed to send Telegram message: {e}");
                return;
            }
        };

        if !resp.status().is_success() {
            error!(
                "Failed to send Telegram message: {:?}",
                resp.text()
                    .await
                    .unwrap_or_else(|_| "No response body".to_string())
            );
        }
    }
}
