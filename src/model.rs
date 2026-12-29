use egui::TextureHandle;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NavView {
    MyStorage,
    Starred,
    Recent,
    Notes,
    Trash,
    AllFolders,
    Folder(usize),
}

#[derive(Debug, Clone)]
pub struct SavedNote {
    #[allow(dead_code)]
    pub message_id: i32,
    pub text: String,
    pub date_label: String,
    pub sort_timestamp: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Grid,
    List,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    DateDesc,
    NameAsc,
    NameDesc,
    SizeDesc,
}

impl SortOrder {
    pub fn label(&self) -> &'static str {
        match self {
            Self::DateDesc => "Date modified",
            Self::NameAsc => "Name (A–Z)",
            Self::NameDesc => "Name (Z–A)",
            Self::SizeDesc => "Largest first",
        }
    }
}

#[derive(Clone)]
pub struct FolderItem {
    pub id: usize,
    pub name: String,
    pub display_count_hint: usize,
    pub display_size_hint: u64,
    pub shared: bool,
}

#[derive(Clone)]
pub struct FileEntry {
    pub id: usize,
    pub folder_id: Option<usize>, // None = My Storage root
    pub name: String,
    pub ext_badge: String,
    pub size_bytes: u64,
    pub date_label: String,
    pub sort_timestamp: u64,
    pub duration_badge: Option<String>,
    pub starred: bool,
    pub trashed: bool,
    pub last_opened: u64,
    pub texture: Option<TextureHandle>,
    pub local_path: Option<PathBuf>,
    #[allow(dead_code)]
    pub telegram_message_id: Option<i32>,
}

impl FileEntry {
    pub fn size_label(&self) -> String {
        format_bytes(self.size_bytes)
    }

    pub fn is_video(&self) -> bool {
        matches!(self.ext_badge.as_str(), "MOV" | "MP4" | "MKV" | "WEBM" | "AVI")
    }

    pub fn is_audio(&self) -> bool {
        matches!(self.ext_badge.as_str(), "MP3" | "FLAC" | "WAV" | "OGG" | "M4A" | "AAC")
    }

    pub fn is_text(&self) -> bool {
        matches!(
            self.ext_badge.as_str(),
            "TXT" | "MD" | "RS" | "JS" | "TS" | "TSX" | "JSX" | "PY" | "JSON" | "TOML"
                | "YAML" | "YML" | "CSV" | "LOG" | "HTML" | "CSS" | "XML" | "INI" | "SH" | "PS1"
        )
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}
