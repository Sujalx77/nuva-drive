use super::{ProviderCapabilities, ProviderKind, ProviderStatus, StorageProvider};

/// Phase 2 Google Drive adapter stub implementing `StorageProvider`.
/// Planned integration: OAuth 2.0 PKCE loopback login + Drive API v3.
pub struct GoogleDriveProvider {
    _client_id: Option<String>,
}

impl GoogleDriveProvider {
    pub fn new() -> Self {
        Self { _client_id: None }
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
        ProviderStatus::ComingSoon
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
