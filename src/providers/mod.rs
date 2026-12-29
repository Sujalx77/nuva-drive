pub mod google_drive;
pub mod telegram;

use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderKind {
    Telegram,
    GoogleDrive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderStatus {
    Connected,
    Configured,
    Disconnected,
    ComingSoon,
}

impl ProviderStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Connected => "Connected",
            Self::Configured => "Ready (keys saved)",
            Self::Disconnected => "Not configured",
            Self::ComingSoon => "Phase 2",
        }
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ProviderCapabilities {
    pub unlimited_storage: bool,
    pub folders_as_channels: bool,
    pub oauth_required: bool,
    pub media_streaming: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ProviderEntry {
    pub kind: ProviderKind,
    pub display_name: &'static str,
    pub phase: u8,
    pub status: ProviderStatus,
    pub capabilities: ProviderCapabilities,
    pub summary: &'static str,
}

/// Core contract for pluggable cloud storage backends in pure Rust Nuva Drive.
pub trait StorageProvider {
    fn kind(&self) -> ProviderKind;
    fn display_name(&self) -> &'static str;
    fn phase(&self) -> u8;
    fn status(&self) -> ProviderStatus;
    fn capabilities(&self) -> ProviderCapabilities;
    fn summary(&self) -> &'static str;

    fn describe(&self) -> ProviderEntry {
        ProviderEntry {
            kind: self.kind(),
            display_name: self.display_name(),
            phase: self.phase(),
            status: self.status(),
            capabilities: self.capabilities(),
            summary: self.summary(),
        }
    }
}

/// Unified folder metadata across providers (String IDs work for both
/// Telegram channel IDs and Google Drive file IDs).
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ProviderFolder {
    pub id: String,
    pub provider: ProviderKind,
    pub name: String,
}

/// Unified file metadata across providers.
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

/// Registry exposing Phase 1 Telegram Cloud and Phase 2 Google Drive.
pub struct ProviderRegistry {
    pub telegram: telegram::TelegramProvider,
    pub google_drive: google_drive::GoogleDriveProvider,
}

impl ProviderRegistry {
    pub fn new(
        telegram_config: telegram::TelegramConfig,
        gdrive_config: google_drive::GoogleDriveConfig,
    ) -> Self {
        Self {
            telegram: telegram::TelegramProvider::new(telegram_config),
            google_drive: google_drive::GoogleDriveProvider::new(gdrive_config),
        }
    }

    pub fn entries(&self) -> Vec<ProviderEntry> {
        vec![self.telegram.describe(), self.google_drive.describe()]
    }
}
