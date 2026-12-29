pub mod telegram;

use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderKind {
    Telegram,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderStatus {
    Connected,
    Configured,
    Disconnected,
}

impl ProviderStatus {
    #[allow(dead_code)]
    pub fn label(&self) -> &'static str {
        match self {
            Self::Connected => "Connected",
            Self::Configured => "Ready (keys saved)",
            Self::Disconnected => "Not configured",
        }
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ProviderCapabilities {
    pub unlimited_storage: bool,
    pub folders_as_channels: bool,
    pub media_streaming: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ProviderEntry {
    pub kind: ProviderKind,
    pub display_name: &'static str,
    pub status: ProviderStatus,
    pub capabilities: ProviderCapabilities,
    pub summary: &'static str,
}

/// Core contract for cloud storage backend.
#[allow(dead_code)]
pub trait StorageProvider {
    fn kind(&self) -> ProviderKind;
    fn display_name(&self) -> &'static str;
    fn status(&self) -> ProviderStatus;
    fn capabilities(&self) -> ProviderCapabilities;
    fn summary(&self) -> &'static str;

    fn describe(&self) -> ProviderEntry {
        ProviderEntry {
            kind: self.kind(),
            display_name: self.display_name(),
            status: self.status(),
            capabilities: self.capabilities(),
            summary: self.summary(),
        }
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ProviderFolder {
    pub id: String,
    pub provider: ProviderKind,
    pub name: String,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ProviderFile {
    pub id: String,
    pub provider: ProviderKind,
    pub folder_id: Option<String>,
    pub name: String,
    pub size_bytes: u64,
    pub local_path: Option<PathBuf>,
}

pub struct ProviderRegistry {
    pub telegram: telegram::TelegramProvider,
}

impl ProviderRegistry {
    pub fn new(telegram_config: telegram::TelegramConfig) -> Self {
        Self {
            telegram: telegram::TelegramProvider::new(telegram_config),
        }
    }
}
