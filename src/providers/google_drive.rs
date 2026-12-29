use super::{ProviderCapabilities, ProviderKind, ProviderStatus, StorageProvider};

#[derive(Debug, Clone, Default)]
pub struct GoogleDriveConfig {
    pub client_id: String,
    pub client_secret: String,
}

impl GoogleDriveConfig {
    pub fn is_complete(&self) -> bool {
        self.client_id.trim().len() >= 12 && self.client_secret.trim().len() >= 8
    }
}

/// Phase 2 Google Drive provider implementing `StorageProvider`.
/// Uses OAuth 2.0 PKCE loopback login + Drive REST API v3.
pub struct GoogleDriveProvider {
    pub config: GoogleDriveConfig,
    pub connected: bool,
}

impl GoogleDriveProvider {
    pub fn new(config: GoogleDriveConfig) -> Self {
        Self {
            config,
            connected: false,
        }
    }
}

impl StorageProvider for GoogleDriveProvider {
    fn kind(&self) -> ProviderKind {
        ProviderKind::GoogleDrive
    }

    fn display_name(&self) -> &'static str {
        "Google Drive"
    }

    fn phase(&self) -> u8 {
        2
    }

    fn status(&self) -> ProviderStatus {
        if self.connected {
            ProviderStatus::Connected
        } else if self.config.is_complete() {
            ProviderStatus::Configured
        } else {
            ProviderStatus::ComingSoon
        }
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            unlimited_storage: false,
            folders_as_channels: false,
            oauth_required: true,
            media_streaming: true,
        }
    }

    fn summary(&self) -> &'static str {
        "OAuth 2.0 + Google Drive API v3 connector (Phase 2)."
    }
}
