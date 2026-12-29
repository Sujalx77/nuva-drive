use super::{ProviderCapabilities, ProviderKind, ProviderStatus, StorageProvider};

#[derive(Debug, Clone, Default)]
pub struct TelegramConfig {
    pub api_id: String,
    pub api_hash: String,
    pub phone: String,
}

impl TelegramConfig {
    pub fn is_complete(&self) -> bool {
        let id_ok = self.api_id.trim().parse::<i32>().is_ok();
        let hash_ok = self.api_hash.trim().len() >= 16;
        id_ok && hash_ok
    }
}

pub struct TelegramProvider {
    pub config: TelegramConfig,
    pub connected: bool,
}

impl TelegramProvider {
    pub fn new(config: TelegramConfig) -> Self {
        let connected = false;
        Self { config, connected }
    }
}

impl StorageProvider for TelegramProvider {
    fn kind(&self) -> ProviderKind {
        ProviderKind::Telegram
    }

    fn display_name(&self) -> &'static str {
        "Telegram Cloud"
    }

    fn phase(&self) -> u8 {
        1
    }

    fn status(&self) -> ProviderStatus {
        if self.connected {
            ProviderStatus::Connected
        } else if self.config.is_complete() {
            ProviderStatus::Configured
        } else {
            ProviderStatus::Disconnected
        }
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            unlimited_storage: true,
            folders_as_channels: true,
            oauth_required: false,
            media_streaming: true,
        }
    }

    fn summary(&self) -> &'static str {
        "Saved Messages & private channels via official Telegram MTProto API."
    }
}
