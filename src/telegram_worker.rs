use crate::persistence;
use grammers_client::types::media::Media;
use grammers_client::types::{LoginToken, PasswordToken};
use grammers_client::{Client, InputMessage, SignInError};
use grammers_mtsender::SenderPool;
use grammers_session::storages::SqliteSession;
use grammers_session::types::{PeerAuth, PeerId, PeerRef};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use tokio::sync::oneshot;

#[derive(Debug, Clone)]
pub struct RemoteFolder {
    pub name: String,
    pub item_count: usize,
}

#[derive(Debug, Clone)]
pub struct RemoteFile {
    pub message_id: i32,
    pub name: String,
    pub ext_badge: String,
    pub size_bytes: u64,
    pub date_label: String,
    pub sort_timestamp: u64,
}

#[derive(Debug, Clone)]
pub enum TelegramCommand {
    Connect {
        api_id: i32,
        api_hash: String,
        phone: String,
    },
    SubmitCode(String),
    SubmitPassword(String),
    SyncAll,
    UploadFile {
        path: PathBuf,
        display_name: String,
    },
    SendNote {
        text: String,
    },
    DownloadFile {
        message_id: i32,
        dest_path: PathBuf,
        display_name: String,
    },
    FetchPreview {
        message_id: i32,
        display_name: String,
    },
    Disconnect,
}

#[derive(Debug, Clone)]
pub struct RemoteNote {
    pub message_id: i32,
    pub text: String,
    pub date_label: String,
    pub sort_timestamp: u64,
}

#[derive(Debug, Clone)]
pub enum TelegramEvent {
    Connecting,
    CodeSent { phone: String },
    PasswordRequired,
    Connected { user_label: String },
    Synced {
        folders: Vec<RemoteFolder>,
        files: Vec<RemoteFile>,
        notes: Vec<RemoteNote>,
    },
    Uploading { name: String },
    FileUploaded {
        file: RemoteFile,
        local_path: PathBuf,
    },
    NoteSent {
        note: RemoteNote,
    },
    Downloading {
        name: String,
    },
    FileDownloaded {
        message_id: i32,
        name: String,
        dest_path: PathBuf,
    },
    PreviewCached {
        message_id: i32,
        path: PathBuf,
    },
    Disconnected,
    Error(String),
}

pub struct TelegramWorker {
    tx: Sender<TelegramCommand>,
    pub rx: Receiver<TelegramEvent>,
}

impl TelegramWorker {
    pub fn spawn() -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<TelegramCommand>();
        let (evt_tx, evt_rx) = mpsc::channel::<TelegramEvent>();

        std::thread::Builder::new()
            .name("nuva-telegram-worker".to_string())
            .spawn(move || {
                let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_io()
                    .enable_time()
                    .build()
                else {
                    let _ = evt_tx.send(TelegramEvent::Error("Failed to start async runtime".into()));
                    return;
                };

                rt.block_on(async move {
                    let mut client: Option<Client> = None;
                    let mut login_token: Option<LoginToken> = None;
                    let mut password_token: Option<PasswordToken> = None;
                    let mut runner_stop: Option<oneshot::Sender<()>> = None;

                    while let Ok(cmd) = cmd_rx.recv() {
                        match cmd {
                            TelegramCommand::Connect { api_id, api_hash, phone } => {
                                let _ = evt_tx.send(TelegramEvent::Connecting);
                                if let Some(stop) = runner_stop.take() {
                                    let _ = stop.send(());
                                }
                                let dir = persistence::config_dir();
                                if let Err(e) = std::fs::create_dir_all(&dir) {
                                    let _ = evt_tx.send(TelegramEvent::Error(format!("Config dir error: {e}")));
                                    continue;
                                }
                                let session_path = dir.join("telegram.session");
                                let session = match SqliteSession::open(&session_path) {
                                    Ok(s) => Arc::new(s),
                                    Err(e) => {
                                        let _ = evt_tx.send(TelegramEvent::Error(format!("Session error: {e}")));
                                        continue;
                                    }
                                };
                                let pool = SenderPool::new(session, api_id);
                                let tg = Client::new(&pool);
                                let SenderPool { runner, .. } = pool;
                                let (stop_tx, stop_rx) = oneshot::channel::<()>();
                                tokio::spawn(async move {
                                    tokio::select! {
                                        _ = runner.run() => {}
                                        _ = stop_rx => {}
                                    }
                                });
                                runner_stop = Some(stop_tx);

                                match tg.is_authorized().await {
                                    Ok(true) => {
                                        let label = tg
                                            .get_me()
                                            .await
                                            .ok()
                                            .and_then(|u| {
                                                u.username()
                                                    .map(|s| format!("@{s}"))
                                                    .or_else(|| u.first_name().map(|s| s.to_string()))
                                            })
                                            .unwrap_or_else(|| "Telegram Account".to_string());
                                        client = Some(tg);
                                        let _ = evt_tx.send(TelegramEvent::Connected { user_label: label });
                                    }
                                    Ok(false) => {
                                        let phone = phone.trim().to_string();
                                        if phone.is_empty() {
                                            client = Some(tg);
                                            let _ = evt_tx.send(TelegramEvent::Error("Enter your phone number (with country code, e.g. +91...).".into()));
                                            continue;
                                        }
                                        match tg.request_login_code(&phone, api_hash.trim()).await {
                                            Ok(tok) => {
                                                login_token = Some(tok);
                                                client = Some(tg);
                                                let _ = evt_tx.send(TelegramEvent::CodeSent { phone });
                                            }
                                            Err(e) => {
                                                client = Some(tg);
                                                let _ = evt_tx.send(TelegramEvent::Error(format!("Login code request failed: {e}")));
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        let _ = evt_tx.send(TelegramEvent::Error(format!("Connection failed: {e}")));
                                    }
                                }
                            }
                            TelegramCommand::SubmitCode(code) => {
                                let (Some(tg), Some(tok)) = (client.as_ref(), login_token.take()) else {
                                    let _ = evt_tx.send(TelegramEvent::Error("Start connection first before entering the code.".into()));
                                    continue;
                                };
                                match tg.sign_in(&tok, code.trim()).await {
                                    Ok(user) => {
                                        let label = user
                                            .username()
                                            .map(|s| format!("@{s}"))
                                            .unwrap_or_else(|| user.first_name().unwrap_or("Telegram").to_string());
                                        let _ = evt_tx.send(TelegramEvent::Connected { user_label: label });
                                    }
                                    Err(SignInError::PasswordRequired(pw_tok)) => {
                                        password_token = Some(pw_tok);
                                        let _ = evt_tx.send(TelegramEvent::PasswordRequired);
                                    }
                                    Err(e) => {
                                        login_token = Some(tok);
                                        let _ = evt_tx.send(TelegramEvent::Error(format!("Sign-in failed: {e}")));
                                    }
                                }
                            }
                            TelegramCommand::SubmitPassword(password) => {
                                let (Some(tg), Some(tok)) = (client.as_ref(), password_token.take()) else {
                                    let _ = evt_tx.send(TelegramEvent::Error("No 2FA password prompt is active.".into()));
                                    continue;
                                };
                                match tg.check_password(tok, password.trim()).await {
                                    Ok(user) => {
                                        let label = user
                                            .username()
                                            .map(|s| format!("@{s}"))
                                            .unwrap_or_else(|| user.first_name().unwrap_or("Telegram").to_string());
                                        let _ = evt_tx.send(TelegramEvent::Connected { user_label: label });
                                    }
                                    Err(e) => {
                                        let _ = evt_tx.send(TelegramEvent::Error(format!("2FA verification failed: {e}")));
                                    }
                                }
                            }
                            TelegramCommand::SyncAll => {
                                let Some(tg) = client.as_ref() else {
                                    let _ = evt_tx.send(TelegramEvent::Error("Connect to Telegram first.".into()));
                                    continue;
                                };
                                // 1. Sync only real Telegram Channels as cloud folders (skip random group chats)
                                let mut folders = Vec::new();
                                let mut dialogs = tg.iter_dialogs();
                                while let Ok(Some(dialog)) = dialogs.next().await {
                                    if matches!(dialog.peer(), grammers_client::types::Peer::Channel(_)) {
                                        let name = dialog.peer().name().unwrap_or("Channel").to_string();
                                        folders.push(RemoteFolder {
                                            name,
                                            item_count: 0,
                                        });
                                        if folders.len() >= 30 {
                                            break;
                                        }
                                    }
                                }
                                // 2. Sync real files & saved text notes stored in Saved Messages
                                let mut files = Vec::new();
                                let mut notes = Vec::new();
                                let mut preview_jobs: Vec<(i32, String)> = Vec::new();
                                let saved_peer = PeerRef {
                                    id: PeerId::self_user(),
                                    auth: PeerAuth::default(),
                                };
                                let mut msgs = tg.iter_messages(saved_peer);
                                while let Ok(Some(msg)) = msgs.next().await {
                                    if let Some(rf) = message_to_remote_file(&msg) {
                                        let is_img = matches!(rf.ext_badge.as_str(), "PNG" | "JPG" | "JPEG" | "WEBP");
                                        if is_img && rf.size_bytes <= 15 * 1024 * 1024 && preview_jobs.len() < 32 {
                                            preview_jobs.push((rf.message_id, rf.name.clone()));
                                        }
                                        files.push(rf);
                                    } else {
                                        let txt = msg.text().trim().to_string();
                                        if !txt.is_empty() && notes.len() < 500 {
                                            notes.push(RemoteNote {
                                                message_id: msg.id(),
                                                text: txt,
                                                date_label: msg.date().format("%d %b %Y").to_string(),
                                                sort_timestamp: msg.date().timestamp().max(0) as u64,
                                            });
                                        }
                                    }
                                    if files.len() >= 1000 && notes.len() >= 500 {
                                        break;
                                    }
                                }
                                let _ = evt_tx.send(TelegramEvent::Synced { folders, files, notes });

                                // 3. Background cache thumbnails for synced images so grid shows real previews
                                let cache_dir = persistence::config_dir().join("cache");
                                let _ = std::fs::create_dir_all(&cache_dir);
                                for (mid, name) in preview_jobs {
                                    let safe: String = name
                                        .chars()
                                        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' { c } else { '_' })
                                        .collect();
                                    let target = cache_dir.join(format!("{mid}_{safe}"));
                                    if target.exists() && std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0) > 0 {
                                        let _ = evt_tx.send(TelegramEvent::PreviewCached {
                                            message_id: mid,
                                            path: target,
                                        });
                                        continue;
                                    }
                                    if let Some(msg) = find_saved_message(tg, saved_peer, mid).await {
                                        if matches!(msg.download_media(&target).await, Ok(true)) {
                                            let _ = evt_tx.send(TelegramEvent::PreviewCached {
                                                message_id: mid,
                                                path: target,
                                            });
                                        }
                                    }
                                }
                            }
                            TelegramCommand::UploadFile { path, display_name } => {
                                let Some(tg) = client.as_ref() else {
                                    let _ = evt_tx.send(TelegramEvent::Error("Connect to Telegram first to upload to cloud.".into()));
                                    continue;
                                };
                                let _ = evt_tx.send(TelegramEvent::Uploading { name: display_name.clone() });
                                let saved_peer = PeerRef {
                                    id: PeerId::self_user(),
                                    auth: PeerAuth::default(),
                                };
                                let uploaded = match tg.upload_file(&path).await {
                                    Ok(u) => u,
                                    Err(e) => {
                                        let _ = evt_tx.send(TelegramEvent::Error(format!("Upload failed for {display_name}: {e}")));
                                        continue;
                                    }
                                };
                                let input_msg = InputMessage::new().text(&display_name).file(uploaded);
                                match tg.send_message(saved_peer, input_msg).await {
                                    Ok(sent) => {
                                        let size_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                                        let ext_badge = path
                                            .extension()
                                            .and_then(|s| s.to_str())
                                            .map(|s| s.to_uppercase())
                                            .unwrap_or_else(|| "FILE".to_string());
                                        let rf = RemoteFile {
                                            message_id: sent.id(),
                                            name: display_name,
                                            ext_badge,
                                            size_bytes,
                                            date_label: "Saved to Telegram".to_string(),
                                            sort_timestamp: sent.date().timestamp().max(0) as u64,
                                        };
                                        let _ = evt_tx.send(TelegramEvent::FileUploaded {
                                            file: rf,
                                            local_path: path,
                                        });
                                    }
                                    Err(e) => {
                                        let _ = evt_tx.send(TelegramEvent::Error(format!("Send to Saved Messages failed: {e}")));
                                    }
                                }
                            }
                            TelegramCommand::SendNote { text } => {
                                let Some(tg) = client.as_ref() else {
                                    let _ = evt_tx.send(TelegramEvent::Error("Connect to Telegram first to save notes.".into()));
                                    continue;
                                };
                                let trimmed = text.trim().to_string();
                                if trimmed.is_empty() {
                                    continue;
                                }
                                let saved_peer = PeerRef {
                                    id: PeerId::self_user(),
                                    auth: PeerAuth::default(),
                                };
                                match tg.send_message(saved_peer, InputMessage::new().text(&trimmed)).await {
                                    Ok(sent) => {
                                        let note = RemoteNote {
                                            message_id: sent.id(),
                                            text: trimmed,
                                            date_label: sent.date().format("%d %b %Y").to_string(),
                                            sort_timestamp: sent.date().timestamp().max(0) as u64,
                                        };
                                        let _ = evt_tx.send(TelegramEvent::NoteSent { note });
                                    }
                                    Err(e) => {
                                        let _ = evt_tx.send(TelegramEvent::Error(format!("Failed to save note: {e}")));
                                    }
                                }
                            }
                            TelegramCommand::DownloadFile {
                                message_id,
                                dest_path,
                                display_name,
                            } => {
                                let Some(tg) = client.as_ref() else {
                                    let _ = evt_tx.send(TelegramEvent::Error("Connect to Telegram first to download files.".into()));
                                    continue;
                                };
                                let _ = evt_tx.send(TelegramEvent::Downloading {
                                    name: display_name.clone(),
                                });
                                if let Some(parent) = dest_path.parent() {
                                    let _ = std::fs::create_dir_all(parent);
                                }
                                let saved_peer = PeerRef {
                                    id: PeerId::self_user(),
                                    auth: PeerAuth::default(),
                                };
                                let Some(msg) = find_saved_message(tg, saved_peer, message_id).await else {
                                    let _ = evt_tx.send(TelegramEvent::Error(format!("'{display_name}' (id {message_id}) was not found in Saved Messages.")));
                                    continue;
                                };
                                match msg.download_media(&dest_path).await {
                                    Ok(true) => {
                                        let size = std::fs::metadata(&dest_path).map(|m| m.len()).unwrap_or(0);
                                        if size > 0 {
                                            let _ = evt_tx.send(TelegramEvent::FileDownloaded {
                                                message_id,
                                                name: display_name,
                                                dest_path,
                                            });
                                        } else {
                                            let _ = evt_tx.send(TelegramEvent::Error(format!("Downloaded '{display_name}' was empty (0 bytes).")));
                                        }
                                    }
                                    Ok(false) => {
                                        let _ = evt_tx.send(TelegramEvent::Error(format!("'{display_name}' has no downloadable media.")));
                                    }
                                    Err(e) => {
                                        let _ = evt_tx.send(TelegramEvent::Error(format!("Download failed for '{display_name}': {e}")));
                                    }
                                }
                            }
                            TelegramCommand::FetchPreview {
                                message_id,
                                display_name,
                            } => {
                                let Some(tg) = client.as_ref() else {
                                    continue;
                                };
                                let cache_dir = persistence::config_dir().join("cache");
                                let _ = std::fs::create_dir_all(&cache_dir);
                                let safe: String = display_name
                                    .chars()
                                    .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' { c } else { '_' })
                                    .collect();
                                let target = cache_dir.join(format!("{message_id}_{safe}"));
                                if target.exists() && std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0) > 0 {
                                    let _ = evt_tx.send(TelegramEvent::PreviewCached {
                                        message_id,
                                        path: target,
                                    });
                                    continue;
                                }
                                let saved_peer = PeerRef {
                                    id: PeerId::self_user(),
                                    auth: PeerAuth::default(),
                                };
                                if let Some(msg) = find_saved_message(tg, saved_peer, message_id).await {
                                    match msg.download_media(&target).await {
                                        Ok(true) => {
                                            let _ = evt_tx.send(TelegramEvent::PreviewCached {
                                                message_id,
                                                path: target,
                                            });
                                        }
                                        Ok(false) => {}
                                        Err(e) => {
                                            let _ = evt_tx.send(TelegramEvent::Error(format!("Preview download failed: {e}")));
                                        }
                                    }
                                }
                            }
                            TelegramCommand::Disconnect => {
                                if let Some(stop) = runner_stop.take() {
                                    let _ = stop.send(());
                                }
                                client = None;
                                login_token = None;
                                password_token = None;
                                let _ = evt_tx.send(TelegramEvent::Disconnected);
                            }
                        }
                    }
                });
            })
            .expect("spawn telegram worker");

        Self { tx: cmd_tx, rx: evt_rx }
    }

    pub fn send(&self, cmd: TelegramCommand) {
        let _ = self.tx.send(cmd);
    }
}

async fn find_saved_message(
    tg: &Client,
    saved_peer: PeerRef,
    message_id: i32,
) -> Option<grammers_client::types::Message> {
    if let Ok(rows) = tg.get_messages_by_id(saved_peer, &[message_id]).await {
        if let Some(Some(msg)) = rows.into_iter().next() {
            return Some(msg);
        }
    }
    // Fallback: iterate Saved Messages directly (bypasses PeerAuth mismatch on self peer)
    let mut msgs = tg.iter_messages(saved_peer);
    let mut checked = 0usize;
    while let Ok(Some(msg)) = msgs.next().await {
        if msg.id() == message_id {
            return Some(msg);
        }
        checked += 1;
        if checked >= 1200 {
            break;
        }
    }
    None
}

fn message_to_remote_file(msg: &grammers_client::types::Message) -> Option<RemoteFile> {
    let media = msg.media()?;
    let (name, size_bytes) = match media {
        Media::Document(doc) => {
            let n = if !doc.name().is_empty() {
                doc.name().to_string()
            } else if !msg.text().trim().is_empty() {
                msg.text().trim().to_string()
            } else {
                format!("document_{}", msg.id())
            };
            (n, doc.size().max(0) as u64)
        }
        Media::Photo(photo) => {
            let n = if !msg.text().trim().is_empty() {
                msg.text().trim().to_string()
            } else {
                format!("photo_{}.jpg", msg.id())
            };
            (n, photo.size().max(0) as u64)
        }
        _ => return None,
    };

    let ext_badge = std::path::Path::new(&name)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_uppercase())
        .unwrap_or_else(|| "FILE".to_string());

    let date_label = msg.date().format("%d %b %Y").to_string();
    let sort_timestamp = msg.date().timestamp().max(0) as u64;

    Some(RemoteFile {
        message_id: msg.id(),
        name,
        ext_badge,
        size_bytes,
        date_label,
        sort_timestamp,
    })
}
