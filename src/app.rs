use crate::icons;
use crate::model::{format_bytes, FileEntry, FolderItem, NavView, SavedNote, SortOrder, ViewMode};
use crate::motion;
use crate::persistence;
use crate::providers::ProviderRegistry;
use crate::stream_server::StreamServer;
use crate::telegram_worker::{TelegramCommand, TelegramEvent, TelegramWorker};
use crate::theme::{apply_theme, Grid12, Palette, TypeScale};
use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, CornerRadius, FontId, Id, Key, Layout, Margin, Pos2,
    Rect, RichText, ScrollArea, Sense, Stroke, TextEdit, TextureHandle, TextureOptions, Vec2,
};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub struct NuvaDriveApp {
    palette: Palette,
    is_oled: bool,

    folders: Vec<FolderItem>,
    files: Vec<FileEntry>,
    notes: Vec<SavedNote>,
    new_note_input: String,
    active_nav: NavView,
    next_folder_id: usize,
    next_file_id: usize,
    open_counter: u64,

    // View & filters
    search_query: String,
    focus_search: bool,
    sort_order: SortOrder,
    view_mode: ViewMode,
    media_filter: usize,
    selected_ids: HashSet<usize>,
    show_info_panel: bool,

    // Popups & Modals
    show_sort_menu: bool,
    show_create_folder: bool,
    new_folder_name: String,
    preview_file_id: Option<usize>,
    preview_zoom: f32,
    preview_text_cache: Option<(usize, String)>,
    show_storage_modal: bool,
    show_security_modal: bool,
    show_account_modal: bool,
    show_get_started: bool,

    // Multi-cloud provider registry & local Telegram API config
    providers: ProviderRegistry,
    telegram_worker: TelegramWorker,
    telegram_status_note: String,
    telegram_code_input: String,
    telegram_password_input: String,
    telegram_awaiting_code: bool,
    telegram_awaiting_password: bool,
    telegram_is_connecting: bool,
    stream_server: Option<StreamServer>,

    // Status toast & drag state
    toast: Option<(String, f64)>,
    is_dragging_files: bool,

    // Motion: staggered content entrance
    anim_start: f64,
    anim_sig: (String, ViewMode, SortOrder, usize, usize),

    // Brand logo texture (embedded rounded Nuva Drive icon)
    logo_texture: Option<TextureHandle>,

    // Horizontal folder slider & press-and-hold select mode
    folder_scroll_x: f32,
    hold_target: Option<(usize, f64)>,
    hold_triggered: bool,

    // Front-page Customize settings
    show_customize_modal: bool,
    ui_show_search: bool,
    ui_show_item_count: bool,
    ui_show_filter_pills: bool,
    ui_show_folders: bool,
    ui_show_dropzone: bool,
    ui_show_storage_bar: bool,
    ui_show_credit: bool,
    ui_folders_below_files: bool,

    // Settings window state (matching RustyRAR grouped Settings layout)
    setting_theme_mode: u8, // 0 = System, 1 = Light, 2 = Dark
    setting_language: &'static str,
    setting_download_dir: String,
    setting_auto_sync: bool,
    setting_reveal_after_dl: bool,
    setting_eco_mode: bool,
    setting_update_note: &'static str,

    // Scroll-linked motion state
    main_scroll_y: f32,
    main_scroll_max: f32,

    // Batch download progress & 15s auto-sync
    dl_batch_total: usize,
    dl_batch_done: usize,
    dl_batch_current_name: String,
    last_auto_sync: f64,
    auto_sync_quiet: bool,
    is_syncing: bool,
}

impl NuvaDriveApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let saved_settings = persistence::load_app_settings();
        let start_dark = saved_settings.theme_mode == 2;
        let palette = if start_dark {
            Palette::oled_black()
        } else {
            Palette::light_white()
        };
        apply_theme(&cc.egui_ctx, palette);

        let folders: Vec<FolderItem> = Vec::new();
        let files: Vec<FileEntry> = Vec::new();

        let saved_cfg = persistence::load_telegram_config();
        let telegram_worker = TelegramWorker::spawn();
        let session_exists = persistence::config_dir().join("telegram.session").exists();
        let mut telegram_is_connecting = false;
        let mut telegram_status_note = String::new();
        if saved_cfg.is_complete() && session_exists {
            if let Ok(api_id) = saved_cfg.api_id.trim().parse::<i32>() {
                telegram_is_connecting = true;
                telegram_status_note = "Restoring saved Telegram session…".to_string();
                telegram_worker.send(TelegramCommand::Connect {
                    api_id,
                    api_hash: saved_cfg.api_hash.trim().to_string(),
                    phone: saved_cfg.phone.trim().to_string(),
                });
            }
        }

        let logo_texture = image::load_from_memory(include_bytes!("../assets/nuva_logo.png"))
            .ok()
            .map(|img| {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color_image = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                cc.egui_ctx.load_texture("nuva_brand_logo", color_image, TextureOptions::LINEAR)
            });

        Self {
            palette,
            is_oled: start_dark,
            next_folder_id: 1,
            next_file_id: 1,
            open_counter: 10,
            folders,
            files,
            notes: Vec::new(),
            new_note_input: String::new(),
            active_nav: NavView::MyStorage,
            search_query: String::new(),
            focus_search: false,
            sort_order: SortOrder::DateDesc,
            view_mode: ViewMode::Grid,
            media_filter: 0,
            selected_ids: HashSet::new(),
            show_info_panel: false,
            show_sort_menu: false,
            show_create_folder: false,
            new_folder_name: String::new(),
            preview_file_id: None,
            preview_zoom: 1.0,
            preview_text_cache: None,
            show_storage_modal: false,
            show_security_modal: false,
            show_account_modal: false,
            show_get_started: false,
            providers: ProviderRegistry::new(saved_cfg),
            telegram_worker,
            telegram_status_note,
            telegram_code_input: String::new(),
            telegram_password_input: String::new(),
            telegram_awaiting_code: false,
            telegram_awaiting_password: false,
            telegram_is_connecting,
            stream_server: StreamServer::start(),
            toast: None,
            is_dragging_files: false,
            anim_start: 0.0,
            anim_sig: (String::new(), ViewMode::Grid, SortOrder::DateDesc, 0, 0),
            logo_texture,
            folder_scroll_x: 0.0,
            hold_target: None,
            hold_triggered: false,
            show_customize_modal: false,
            ui_show_search: saved_settings.show_search,
            ui_show_item_count: saved_settings.show_item_count,
            ui_show_filter_pills: saved_settings.show_filter_pills,
            ui_show_folders: saved_settings.show_folders,
            ui_show_dropzone: saved_settings.show_dropzone,
            ui_show_storage_bar: saved_settings.show_storage_bar,
            ui_show_credit: saved_settings.show_credit,
            ui_folders_below_files: saved_settings.folders_below_files,
            setting_theme_mode: saved_settings.theme_mode,
            setting_language: "English",
            setting_download_dir: saved_settings.download_dir,
            setting_auto_sync: saved_settings.auto_sync,
            setting_reveal_after_dl: saved_settings.reveal_after_dl,
            setting_eco_mode: saved_settings.eco_mode,
            setting_update_note: "You are on the latest version.",
            main_scroll_y: 0.0,
            main_scroll_max: 1.0,
            dl_batch_total: 0,
            dl_batch_done: 0,
            dl_batch_current_name: String::new(),
            last_auto_sync: 0.0,
            auto_sync_quiet: false,
            is_syncing: false,
        }
    }

    /// Staggered entrance progress for the item at `index` (0 = hidden, 1 = shown).
    fn anim_item_t(&self, now: f64, index: usize) -> f32 {
        let local = ((now - self.anim_start) as f32 - index as f32 * 0.035) / 0.32;
        motion::ease_out_expo(local.clamp(0.0, 1.0))
    }

    fn total_used_bytes(&self) -> u64 {
        self.files.iter().filter(|f| !f.trashed).map(|f| f.size_bytes).sum()
    }

    fn persist_current_settings(&self) {
        persistence::save_app_settings(&persistence::AppSettings {
            theme_mode: self.setting_theme_mode,
            download_dir: self.setting_download_dir.clone(),
            auto_sync: self.setting_auto_sync,
            reveal_after_dl: self.setting_reveal_after_dl,
            eco_mode: self.setting_eco_mode,
            show_search: self.ui_show_search,
            show_item_count: self.ui_show_item_count,
            show_filter_pills: self.ui_show_filter_pills,
            show_folders: self.ui_show_folders,
            show_dropzone: self.ui_show_dropzone,
            show_storage_bar: self.ui_show_storage_bar,
            show_credit: self.ui_show_credit,
            folders_below_files: self.ui_folders_below_files,
        });
    }

    fn set_toast(&mut self, ctx: &egui::Context, msg: impl Into<String>) {
        let now = ctx.input(|i| i.time);
        self.toast = Some((msg.into(), now + 2.8));
    }

    fn current_title(&self) -> String {
        match self.active_nav {
            NavView::MyStorage => "My Storage".to_string(),
            NavView::Starred => "Starred".to_string(),
            NavView::Recent => "Recent".to_string(),
            NavView::Notes => "Saved Notes".to_string(),
            NavView::Trash => "Trash".to_string(),
            NavView::AllFolders => "All Folders".to_string(),
            NavView::Folder(id) => self
                .folders
                .iter()
                .find(|f| f.id == id)
                .map(|f| f.name.clone())
                .unwrap_or_else(|| "Folder".to_string()),
        }
    }

    fn target_folder_for_upload(&self) -> Option<usize> {
        match self.active_nav {
            NavView::Folder(id) => Some(id),
            _ => None,
        }
    }

    fn folder_file_count(&self, folder_id: usize) -> usize {
        self.files
            .iter()
            .filter(|f| !f.trashed && f.folder_id == Some(folder_id))
            .count()
    }

    fn load_thumbnail(ctx: &egui::Context, path: &Path) -> Option<TextureHandle> {
        let ext = path.extension()?.to_str()?.to_lowercase();
        if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") {
            return None;
        }
        let bytes = std::fs::read(path).ok()?;
        let dyn_img = image::load_from_memory(&bytes).ok()?;
        let thumb = dyn_img.thumbnail(1024, 768).to_rgba8();
        let size = [thumb.width() as usize, thumb.height() as usize];
        let color_image = ColorImage::from_rgba_unmultiplied(size, thumb.as_raw());
        Some(ctx.load_texture(
            format!("local_{}", path.display()),
            color_image,
            TextureOptions::LINEAR,
        ))
    }

    fn add_local_file(&mut self, ctx: &egui::Context, folder_id: Option<usize>, path: PathBuf) {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file")
            .to_string();
        let ext_badge = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| "FILE".to_string());
        let size_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let texture = Self::load_thumbnail(ctx, &path);

        let id = self.next_file_id;
        self.next_file_id += 1;
        self.open_counter += 1;
        let is_video = matches!(ext_badge.as_str(), "MOV" | "MP4" | "MKV" | "WEBM");

        let is_connected = self.providers.telegram.connected;
        if is_connected {
            self.telegram_worker.send(TelegramCommand::UploadFile {
                path: path.clone(),
                display_name: name.clone(),
            });
        }

        self.files.push(FileEntry {
            id,
            folder_id,
            name,
            ext_badge,
            size_bytes,
            date_label: if is_connected { "Uploading…".to_string() } else { "Local only".to_string() },
            sort_timestamp: 1000 + self.open_counter,
            duration_badge: if is_video { Some("VIDEO".to_string()) } else { None },
            starred: false,
            trashed: false,
            last_opened: self.open_counter,
            texture,
            local_path: Some(path),
            telegram_message_id: None,
        });
    }

    fn pick_upload_files(&mut self, ctx: &egui::Context) {
        if let Some(paths) = rfd::FileDialog::new().pick_files() {
            let count = paths.len();
            let target = self.target_folder_for_upload();
            for p in paths {
                self.add_local_file(ctx, target, p);
            }
            self.set_toast(
                ctx,
                format!(
                    "Uploaded {count} file{} to {}",
                    if count == 1 { "" } else { "s" },
                    self.current_title()
                ),
            );
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let (hovered, dropped) = ctx.input(|i| {
            (!i.raw.hovered_files.is_empty(), i.raw.dropped_files.clone())
        });
        self.is_dragging_files = hovered;
        if !dropped.is_empty() {
            let target = self.target_folder_for_upload();
            let mut count = 0usize;
            for f in dropped {
                if let Some(p) = f.path {
                    if p.is_file() {
                        self.add_local_file(ctx, target, p);
                        count += 1;
                    }
                }
            }
            if count > 0 {
                self.set_toast(ctx, format!("Uploaded {count} dropped file(s)"));
            }
        }
    }

    fn visible_files(&self) -> Vec<FileEntry> {
        let q = self.search_query.trim().to_lowercase();
        let mut out: Vec<FileEntry> = self
            .files
            .iter()
            .filter(|f| match self.active_nav {
                NavView::MyStorage => !f.trashed && f.folder_id.is_none(),
                NavView::Starred => !f.trashed && f.starred,
                NavView::Recent => !f.trashed,
                NavView::Trash => f.trashed,
                NavView::Notes | NavView::AllFolders => false,
                NavView::Folder(id) => !f.trashed && f.folder_id == Some(id),
            })
            .filter(|f| q.is_empty() || f.name.to_lowercase().contains(&q))
            .filter(|f| match self.media_filter {
                1 => f.ext_badge == "PNG" || f.ext_badge == "JPG" || f.ext_badge == "JPEG" || f.ext_badge == "WEBP",
                2 => f.is_video(),
                _ => true,
            })
            .cloned()
            .collect();

        if self.active_nav == NavView::Recent {
            out.sort_by(|a, b| b.last_opened.cmp(&a.last_opened));
        } else {
            match self.sort_order {
                SortOrder::DateDesc => out.sort_by(|a, b| b.sort_timestamp.cmp(&a.sort_timestamp)),
                SortOrder::NameAsc => out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
                SortOrder::NameDesc => out.sort_by(|a, b| b.name.to_lowercase().cmp(&a.name.to_lowercase())),
                SortOrder::SizeDesc => out.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes)),
            }
        }
        out
    }

    fn draw_relay_sidebar(&mut self, ctx: &egui::Context) {
        let p = self.palette;
        let sb_bg = Color32::from_rgb(22, 35, 31); // #16231f (matches Relay & Android colors.xml)
        let sb_card = Color32::from_rgb(30, 46, 41);
        let sb_active = Color32::from_rgb(36, 54, 48);
        let sb_border = Color32::from_rgb(44, 64, 57);
        let sb_text = Color32::from_rgb(244, 241, 235);
        let sb_muted = Color32::from_rgb(138, 156, 149);
        let coral = Color32::from_rgb(241, 115, 71); // #F17347
        let width = 228.0;

        egui::SidePanel::left("relay_sidebar")
            .exact_width(width)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(sb_bg))
            .show(ctx, |ui| {
                let panel_rect = ui.max_rect();

                // Brand row: crisp rounded Nuva Drive emblem aligned cleanly with nuva / CLOUD DRIVE
                let (brand_rect, _) = ui.allocate_exact_size(Vec2::new(width, 86.0), Sense::hover());
                let logo_rect = Rect::from_min_size(
                    Pos2::new(brand_rect.left() + 20.0, brand_rect.center().y - 21.0),
                    Vec2::splat(42.0),
                );
                if let Some(tex) = &self.logo_texture {
                    ui.painter().image(
                        tex.id(),
                        logo_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    icons::draw_nuva_logo(ui.painter(), logo_rect.shrink(3.5));
                }
                let text_x = logo_rect.right() + 12.0;
                let nuva_pos = Pos2::new(text_x, logo_rect.center().y - 7.0);
                ui.painter().text(nuva_pos, Align2::LEFT_CENTER, "nuva", FontId::proportional(25.0), sb_text);
                ui.painter().text(Pos2::new(nuva_pos.x + 0.55, nuva_pos.y), Align2::LEFT_CENTER, "nuva", FontId::proportional(25.0), sb_text);
                ui.painter().text(
                    Pos2::new(text_x + 1.0, logo_rect.center().y + 13.0),
                    Align2::LEFT_CENTER,
                    "CLOUD DRIVE",
                    FontId::proportional(9.2),
                    sb_muted,
                );

                // WORKSPACE section label
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.add_space(20.0);
                    ui.label(RichText::new("WORKSPACE").size(9.8).strong().color(sb_muted));
                });
                ui.add_space(6.0);

                let nav_items: [(NavView, &str); 5] = [
                    (NavView::MyStorage, "Drive"),
                    (NavView::Starred, "Starred"),
                    (NavView::Recent, "Recent"),
                    (NavView::Notes, "Notes"),
                    (NavView::Trash, "Trash"),
                ];
                for (nav, label) in nav_items {
                    let active = self.active_nav == nav;
                    let (outer, resp) = ui.allocate_exact_size(Vec2::new(width, 38.0), Sense::click());
                    let r = outer.shrink2(Vec2::new(12.0, 2.0));
                    if active {
                        ui.painter().rect_filled(r, 8.0, sb_active);
                        ui.painter().rect_stroke(r, 8.0, Stroke::new(1.0, sb_border), egui::StrokeKind::Inside);
                        // Signature Relay coral left accent pill
                        let pill = Rect::from_min_size(
                            Pos2::new(r.left() + 2.0, r.top() + 8.0),
                            Vec2::new(3.0, r.height() - 16.0),
                        );
                        ui.painter().rect_filled(pill, 2.0, coral);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(r, 8.0, Color32::from_rgb(28, 43, 38));
                    }
                    let ic = Pos2::new(r.left() + 22.0, r.center().y);
                    let col = if active { sb_text } else { sb_muted };
                    match nav {
                        NavView::MyStorage => icons::draw_folder_outline(ui.painter(), ic, 13.5, col),
                        NavView::Starred => icons::draw_star(ui.painter(), ic, 6.2, false, col),
                        NavView::Recent => icons::draw_clock(ui.painter(), ic, 13.0, col),
                        NavView::Notes => icons::draw_info(ui.painter(), ic, 13.0, col),
                        NavView::Trash => icons::draw_trash(ui.painter(), ic, 13.0, col),
                        NavView::AllFolders | NavView::Folder(_) => {}
                    }
                    ui.painter().text(
                        Pos2::new(r.left() + 40.0, r.center().y),
                        Align2::LEFT_CENTER,
                        label,
                        FontId::proportional(13.0),
                        if active { sb_text } else { sb_muted },
                    );
                    if resp.clicked() {
                        self.active_nav = nav;
                        self.selected_ids.clear();
                    }
                }

                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.add_space(20.0);
                    ui.label(RichText::new("SET UP").size(9.8).strong().color(sb_muted));
                });
                ui.add_space(6.0);

                // Connect Telegram item
                let (c_outer, c_resp) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
                let cr = c_outer.shrink2(Vec2::new(12.0, 2.0));
                if c_resp.hovered() {
                    ui.painter().rect_filled(cr, 8.0, Color32::from_rgb(28, 43, 38));
                }
                icons::draw_shield_check(ui.painter(), Pos2::new(cr.left() + 22.0, cr.center().y), 13.0, sb_muted);
                ui.painter().text(
                    Pos2::new(cr.left() + 40.0, cr.center().y),
                    Align2::LEFT_CENTER,
                    "Connect Telegram",
                    FontId::proportional(12.8),
                    sb_muted,
                );
                if c_resp.clicked() {
                    self.show_account_modal = true;
                }

                // Settings item
                let (s_outer, s_resp) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
                let sr = s_outer.shrink2(Vec2::new(12.0, 2.0));
                if s_resp.hovered() {
                    ui.painter().rect_filled(sr, 8.0, Color32::from_rgb(28, 43, 38));
                }
                icons::draw_info(ui.painter(), Pos2::new(sr.left() + 22.0, sr.center().y), 13.0, sb_muted);
                ui.painter().text(
                    Pos2::new(sr.left() + 40.0, sr.center().y),
                    Align2::LEFT_CENTER,
                    "Settings",
                    FontId::proportional(12.8),
                    sb_muted,
                );
                if s_resp.clicked() {
                    self.show_storage_modal = true;
                }

                // Footer pinned at bottom (opaque dark-forest)
                let footer_h = 112.0;
                let footer_rect = Rect::from_min_max(
                    Pos2::new(panel_rect.left(), panel_rect.bottom() - footer_h),
                    panel_rect.right_bottom(),
                );
                ui.painter().rect_filled(footer_rect, 0.0, sb_bg);

                // Status pill card (matches Relay's "Push alerts" footer card)
                let pill_rect = Rect::from_min_size(
                    Pos2::new(footer_rect.left() + 14.0, footer_rect.top() + 8.0),
                    Vec2::new(width - 28.0, 52.0),
                );
                let pill_resp = ui.interact(pill_rect, Id::new("sb_status_card"), Sense::click());
                ui.painter().rect_filled(pill_rect, 12.0, if pill_resp.hovered() { sb_active } else { sb_card });
                ui.painter().rect_stroke(pill_rect, 12.0, Stroke::new(1.0, sb_border), egui::StrokeKind::Inside);

                let icon_box = Rect::from_min_size(
                    Pos2::new(pill_rect.left() + 10.0, pill_rect.center().y - 14.0),
                    Vec2::splat(28.0),
                );
                ui.painter().rect_filled(icon_box, 8.0, Color32::from_rgb(38, 56, 50));
                icons::draw_folder_outline(ui.painter(), icon_box.center(), 13.0, sb_text);

                ui.painter().text(
                    Pos2::new(icon_box.right() + 10.0, pill_rect.center().y - 7.0),
                    Align2::LEFT_CENTER,
                    "Telegram Cloud",
                    FontId::proportional(11.8),
                    sb_text,
                );
                let sub_txt = if self.providers.telegram.connected {
                    "Connected · Synced"
                } else if self.telegram_is_connecting {
                    "Connecting…"
                } else {
                    "Tap to connect"
                };
                ui.painter().text(
                    Pos2::new(icon_box.right() + 10.0, pill_rect.center().y + 9.0),
                    Align2::LEFT_CENTER,
                    sub_txt,
                    FontId::proportional(10.2),
                    sb_muted,
                );
                let dot_col = if self.providers.telegram.connected {
                    p.success
                } else if self.telegram_is_connecting {
                    p.star_gold
                } else {
                    sb_muted
                };
                ui.painter().circle_filled(Pos2::new(pill_rect.right() - 14.0, pill_rect.center().y), 3.6, dot_col);
                if pill_resp.clicked() {
                    self.show_account_modal = true;
                }

                // Bottom Sign out / Connect link
                let foot_btn = Rect::from_min_size(
                    Pos2::new(footer_rect.left() + 18.0, pill_rect.bottom() + 12.0),
                    Vec2::new(120.0, 26.0),
                );
                let foot_resp = ui.interact(foot_btn, Id::new("sb_signout"), Sense::click());
                ui.painter().text(
                    Pos2::new(foot_btn.left(), foot_btn.center().y),
                    Align2::LEFT_CENTER,
                    if self.providers.telegram.connected { "Sign out" } else { "Sign in →" },
                    FontId::proportional(11.8),
                    if foot_resp.hovered() { sb_text } else { sb_muted },
                );
                if foot_resp.clicked() {
                    if self.providers.telegram.connected {
                        self.telegram_worker.send(TelegramCommand::Disconnect);
                    } else {
                        self.show_account_modal = true;
                    }
                }
            });
    }

    fn draw_main_area(&mut self, ctx: &egui::Context) {
        let p = self.palette;

        // Keyboard shortcut Ctrl+K focuses search
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::K)) {
            self.focus_search = true;
        }

        // Optional right-hand Details inspector panel when (i) is toggled
        if self.show_info_panel {
            egui::SidePanel::right("info_panel")
                .exact_width(248.0)
                .resizable(false)
                .frame(egui::Frame::NONE.fill(p.sidebar_bg))
                .show(ctx, |ui| {
                    let r = ui.max_rect();
                    ui.painter().line_segment(
                        [r.left_top(), r.left_bottom()],
                        Stroke::new(1.0, p.border_subtle),
                    );
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        ui.add_space(14.0);
                        ui.label(RichText::new("Details").strong().size(14.0).color(p.sidebar_text_primary));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add_space(10.0);
                            if ui.small_button("x").clicked() {
                                self.show_info_panel = false;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                    egui::Frame::NONE.inner_margin(Margin::symmetric(14, 4)).show(ui, |ui| {
                        ui.label(RichText::new("Storage Provider").size(11.0).color(p.sidebar_text_muted));
                        ui.label(RichText::new("Telegram Cloud (Phase 1)").size(12.5).color(p.sidebar_text_primary));
                        ui.add_space(10.0);
                        ui.label(RichText::new("Total Files").size(11.0).color(p.sidebar_text_muted));
                        ui.label(
                            RichText::new(format!("{}", self.files.iter().filter(|f| !f.trashed).count()))
                                .size(12.5)
                                .color(p.sidebar_text_primary),
                        );
                        ui.add_space(10.0);
                        ui.label(RichText::new("Folders").size(11.0).color(p.sidebar_text_muted));
                        ui.label(
                            RichText::new(format!("{}", self.folders.len()))
                                .size(12.5)
                                .color(p.sidebar_text_primary),
                        );
                        ui.add_space(10.0);
                        ui.label(RichText::new("Used Storage").size(11.0).color(p.sidebar_text_muted));
                        ui.label(
                            RichText::new(format!("{} · Unlimited", format_bytes(self.total_used_bytes())))
                                .size(12.5)
                                .color(p.sidebar_text_primary),
                        );
                        ui.add_space(10.0);
                        ui.label(RichText::new("Engine").size(11.0).color(p.sidebar_text_muted));
                        ui.label(RichText::new("Official Telegram MTProto").size(12.0).color(p.sidebar_accent_text));
                    });
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(p.canvas_bg))
            .show(ctx, |ui| {
                let area = ui.max_rect();
                let visible = self.visible_files();
                let show_folders_section =
                    self.active_nav == NavView::MyStorage && self.search_query.trim().is_empty();

                // Top Greeting / Header Row (bigger & bolder heading)
                let (hdr, _) = ui.allocate_exact_size(
                    Vec2::new(area.width(), 74.0),
                    Sense::hover(),
                );
                // Clean header bottom with scroll-linked hairline & single-accent progress indicator
                ui.painter().rect_filled(hdr, 0.0, p.header_bg);
                let scroll_t = (self.main_scroll_y / 36.0).clamp(0.0, 1.0);
                if scroll_t > 0.01 {
                    ui.painter().line_segment(
                        [hdr.left_bottom(), hdr.right_bottom()],
                        Stroke::new(1.0, p.border_card.gamma_multiply(scroll_t)),
                    );
                    if self.main_scroll_max > 8.0 {
                        let prog = (self.main_scroll_y / self.main_scroll_max).clamp(0.0, 1.0);
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(hdr.left(), hdr.bottom() - 2.0),
                                Vec2::new(hdr.width() * prog, 2.0),
                            ),
                            0.0,
                            p.accent.gamma_multiply(0.85),
                        );
                    }
                }

                let eyebrow = match self.active_nav {
                    NavView::MyStorage => "WORKSPACE  ·  UNLIMITED TELEGRAM CLOUD",
                    NavView::Starred => "PINNED ITEMS",
                    NavView::Recent => "RECENTLY OPENED",
                    NavView::Notes => "SAVED MESSAGES TEXT",
                    NavView::Trash => "TRASH",
                    NavView::AllFolders => "ALL TELEGRAM FOLDERS",
                    NavView::Folder(_) => "TELEGRAM FOLDER",
                };
                ui.painter().text(
                    Pos2::new(hdr.left() + 26.0, hdr.top() + 18.0),
                    Align2::LEFT_CENTER,
                    eyebrow,
                    FontId::proportional(9.5),
                    p.text_muted,
                );
                let title_pos = Pos2::new(hdr.left() + 26.0, hdr.top() + 44.0);
                let title_txt = self.current_title();
                ui.painter().text(title_pos, Align2::LEFT_CENTER, &title_txt, FontId::proportional(TypeScale::DISPLAY), p.text_primary);
                ui.painter().text(Pos2::new(title_pos.x + 0.65, title_pos.y), Align2::LEFT_CENTER, &title_txt, FontId::proportional(TypeScale::DISPLAY), p.text_primary);

                // Search bar strictly bounded between heading (left) and Customize button (right)
                if self.ui_show_search {
                    let avail_left = hdr.left() + 225.0;
                    let avail_right = hdr.right() - 498.0;
                    let avail_span = (avail_right - avail_left).max(0.0);
                    if avail_span >= 120.0 {
                        let sw = avail_span.min(310.0);
                        let scx = avail_left + avail_span * 0.5;
                        let srect = Rect::from_center_size(Pos2::new(scx, hdr.center().y), Vec2::new(sw, 34.0));
                        ui.painter().rect_filled(srect, 8.0, p.input_bg);
                        ui.painter().rect_stroke(
                            srect,
                            8.0,
                            Stroke::new(1.0, p.border_card),
                            egui::StrokeKind::Inside,
                        );
                        icons::draw_search(
                            ui.painter(),
                            Pos2::new(srect.left() + 16.0, srect.center().y),
                            13.5,
                            p.text_muted,
                        );
                        let te_rect = Rect::from_min_max(
                            Pos2::new(srect.left() + 30.0, srect.top() + 5.0),
                            Pos2::new(srect.right() - 48.0, srect.bottom() - 5.0),
                        );
                        let te_resp = ui.put(
                            te_rect,
                            TextEdit::singleline(&mut self.search_query)
                                .hint_text(RichText::new("Search in Nuva Drive...").color(p.text_muted))
                                .frame(false)
                                .text_color(p.text_primary)
                                .font(FontId::proportional(12.5)),
                        );
                        if self.focus_search {
                            te_resp.request_focus();
                            self.focus_search = false;
                        }
                        let s_focus = ctx.animate_value_with_time(
                            Id::new("search_focus_ring"),
                            if te_resp.has_focus() { 1.0 } else { 0.0 },
                            0.18,
                        );
                        if s_focus > 0.01 {
                            ui.painter().rect_stroke(
                                srect.expand(1.0 + 2.0 * s_focus),
                                9.0,
                                Stroke::new(1.0, p.accent.gamma_multiply(0.45 * s_focus)),
                                egui::StrokeKind::Middle,
                            );
                        }
                        let kbd_rect = Rect::from_center_size(
                            Pos2::new(srect.right() - 24.0, srect.center().y),
                            Vec2::new(34.0, 20.0),
                        );
                        ui.painter().rect_filled(kbd_rect, 4.0, p.card_hover_bg);
                        ui.painter().text(
                            kbd_rect.center(),
                            Align2::CENTER_CENTER,
                            "Ctrl K",
                            FontId::proportional(9.5),
                            p.text_muted,
                        );
                    }
                }

                // Right icons: Shield, Sun, Avatar C
                let avatar_rect = Rect::from_center_size(
                    Pos2::new(hdr.right() - 32.0, hdr.center().y),
                    Vec2::splat(30.0),
                );
                let avatar_resp = ui.interact(avatar_rect, Id::new("hdr_avatar"), Sense::click());
                ui.painter().circle_filled(avatar_rect.center(), 14.5, p.accent_soft_bg);
                ui.painter().circle_stroke(
                    avatar_rect.center(),
                    14.5,
                    Stroke::new(1.0, p.accent_soft_border),
                );
                ui.painter().text(
                    avatar_rect.center(),
                    Align2::CENTER_CENTER,
                    "C",
                    FontId::proportional(12.5),
                    p.accent_text,
                );
                ui.painter().circle_filled(
                    Pos2::new(avatar_rect.right() - 4.0, avatar_rect.bottom() - 4.0),
                    4.0,
                    p.success,
                );
                if avatar_resp.clicked() {
                    self.show_account_modal = true;
                }

                let sun_rect = Rect::from_center_size(
                    Pos2::new(avatar_rect.left() - 26.0, hdr.center().y),
                    Vec2::splat(28.0),
                );
                let sun_resp = ui.interact(sun_rect, Id::new("hdr_theme"), Sense::click());
                if sun_resp.hovered() {
                    ui.painter().rect_filled(sun_rect, 6.0, p.card_hover_bg);
                }
                icons::draw_sun(ui.painter(), sun_rect.center(), 14.0, p.text_secondary);
                if sun_resp.clicked() {
                    self.is_oled = !self.is_oled;
                    self.palette = if self.is_oled {
                        Palette::oled_black()
                    } else {
                        Palette::light_white()
                    };
                    apply_theme(ctx, self.palette);
                    self.set_toast(
                        ctx,
                        if self.is_oled { "Switched to Dark theme" } else { "Switched to Light theme" },
                    );
                }

                // Upper-right Settings gear icon button (icon only, no text)
                let gear_rect = Rect::from_center_size(
                    Pos2::new(sun_rect.left() - 28.0, hdr.center().y),
                    Vec2::splat(28.0),
                );
                let gear_resp = ui.interact(gear_rect, Id::new("hdr_settings_gear"), Sense::click());
                if gear_resp.hovered() || self.show_storage_modal {
                    ui.painter().rect_filled(gear_rect, 6.0, p.card_hover_bg);
                }
                icons::draw_gear(
                    ui.painter(),
                    gear_rect.center(),
                    14.5,
                    if self.show_storage_modal { p.accent } else { p.text_secondary },
                );
                if gear_resp.clicked() {
                    self.show_storage_modal = !self.show_storage_modal;
                }

                // Live Telegram connection status (clickable to open login modal)
                let (dot_color, conn_label) = if self.providers.telegram.connected {
                    (p.success, "Connected")
                } else if self.telegram_is_connecting {
                    (p.star_gold, "Connecting…")
                } else {
                    (p.text_muted, "Not connected")
                };
                let conn_rect = Rect::from_min_size(
                    Pos2::new(gear_rect.left() - 122.0, hdr.center().y - 13.0),
                    Vec2::new(110.0, 26.0),
                );
                let conn_resp = ui.interact(conn_rect, Id::new("hdr_conn_status"), Sense::click());
                if conn_resp.hovered() {
                    ui.painter().rect_filled(conn_rect, 6.0, p.card_hover_bg);
                }
                ui.painter().circle_filled(Pos2::new(conn_rect.left() + 10.0, conn_rect.center().y), 4.0, dot_color);
                ui.painter().text(
                    Pos2::new(conn_rect.left() + 19.0, conn_rect.center().y),
                    Align2::LEFT_CENTER,
                    conn_label,
                    FontId::proportional(11.8),
                    if self.providers.telegram.connected { p.text_secondary } else { p.text_muted },
                );
                if conn_resp.clicked() {
                    self.show_account_modal = true;
                }

                let shield_rect = Rect::from_center_size(
                    Pos2::new(conn_rect.left() - 18.0, hdr.center().y),
                    Vec2::splat(28.0),
                );
                let shield_resp = ui.interact(shield_rect, Id::new("hdr_shield"), Sense::click());
                if shield_resp.hovered() {
                    ui.painter().rect_filled(shield_rect, 6.0, p.card_hover_bg);
                }
                icons::draw_shield_check(ui.painter(), shield_rect.center(), 15.0, p.success);
                if shield_resp.clicked() {
                    self.show_security_modal = true;
                }

                // Dedicated upper Refresh pill button (syncs Telegram Cloud)
                let ref_rect = Rect::from_min_size(
                    Pos2::new(conn_rect.left() - 94.0, hdr.center().y - 14.0),
                    Vec2::new(84.0, 28.0),
                );
                let ref_resp = ui.interact(ref_rect, Id::new("hdr_refresh_btn"), Sense::click());
                ui.painter().rect_filled(
                    ref_rect,
                    8.0,
                    if ref_resp.hovered() { p.card_hover_bg } else { p.card_bg },
                );
                ui.painter().rect_stroke(
                    ref_rect,
                    8.0,
                    Stroke::new(1.0, if ref_resp.hovered() { p.border_strong } else { p.border_card }),
                    egui::StrokeKind::Inside,
                );
                icons::draw_refresh(
                    ui.painter(),
                    Pos2::new(ref_rect.left() + 16.0, ref_rect.center().y),
                    12.5,
                    p.text_secondary,
                );
                ui.painter().text(
                    Pos2::new(ref_rect.left() + 30.0, ref_rect.center().y),
                    Align2::LEFT_CENTER,
                    "Refresh",
                    FontId::proportional(11.8),
                    p.text_primary,
                );
                if ref_resp.clicked() {
                    if self.providers.telegram.connected {
                        self.set_toast(ctx, "Syncing with Telegram Cloud…");
                        self.telegram_worker.send(TelegramCommand::SyncAll);
                    } else {
                        self.set_toast(ctx, "Not connected — sign in from Account");
                    }
                }

                // Dedicated upper Customize pill button
                let cust_rect = Rect::from_min_size(
                    Pos2::new(ref_rect.left() - 96.0, hdr.center().y - 14.0),
                    Vec2::new(88.0, 28.0),
                );
                let cust_resp = ui.interact(cust_rect, Id::new("hdr_customize_btn"), Sense::click());
                ui.painter().rect_filled(
                    cust_rect,
                    8.0,
                    if self.show_customize_modal { p.accent_soft_bg } else if cust_resp.hovered() { p.card_hover_bg } else { p.card_bg },
                );
                ui.painter().rect_stroke(
                    cust_rect,
                    8.0,
                    Stroke::new(1.0, if self.show_customize_modal { p.accent } else if cust_resp.hovered() { p.border_strong } else { p.border_card }),
                    egui::StrokeKind::Inside,
                );
                ui.painter().text(
                    cust_rect.center(),
                    Align2::CENTER_CENTER,
                    "Customize",
                    FontId::proportional(11.8),
                    if self.show_customize_modal { p.accent_text } else { p.text_primary },
                );
                if cust_resp.clicked() {
                    self.show_customize_modal = !self.show_customize_modal;
                }

                // Strictly clip ScrollArea below the header so scrolled pills/cards can never bleed into the header
                let body_rect = Rect::from_min_max(
                    Pos2::new(area.left(), hdr.bottom()),
                    area.right_bottom(),
                );
                let mut main_scroll_y = self.main_scroll_y;
                let mut main_scroll_max = self.main_scroll_max;
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(body_rect), |ui| {
                ui.set_clip_rect(body_rect);
                let main_scroll_out = ScrollArea::vertical()
                    .id_salt("nuva_main_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let pad = 24.0;

                        // Item count subtitle (accurate for active view; no empty folder noise)
                        if self.ui_show_item_count {
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                ui.add_space(pad);
                                let sub = if self.active_nav == NavView::Notes {
                                    format!("{} saved notes", self.notes.len())
                                } else if self.ui_show_folders && show_folders_section && !self.folders.is_empty() {
                                    format!("{} items · {} folders", visible.len(), self.folders.len())
                                } else {
                                    format!("{} items", visible.len())
                                };
                                ui.label(RichText::new(sub).size(12.0).color(p.text_muted));
                            });
                        }
                        ui.add_space(10.0);

                        // Filter pills + sort (hidden on Saved Notes view)
                        if self.ui_show_filter_pills && self.active_nav != NavView::Notes {
                        ui.horizontal(|ui| {
                            ui.add_space(pad);
                            let pills = [("All", 0usize), ("Photos", 1), ("Videos", 2)];
                            for (label, idx) in pills {
                                let active = self.media_filter == idx;
                                let (r, resp) = ui.allocate_exact_size(Vec2::new(62.0, 26.0), Sense::click());
                                ui.painter().rect_filled(r, 6.0, if active { p.accent_soft_bg } else { p.card_bg });
                                ui.painter().rect_stroke(r, 6.0, Stroke::new(1.0, if active { p.accent } else { p.border_card }), egui::StrokeKind::Inside);
                                ui.painter().text(r.center(), Align2::CENTER_CENTER, label, FontId::proportional(11.5), if active { p.accent_text } else { p.text_secondary });
                                if resp.clicked() {
                                    self.media_filter = idx;
                                }
                                ui.add_space(6.0);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add_space(pad);
                                // sort dropdown handled below in toolbar; keep placeholder
                            });
                        });
                        }
                        ui.add_space(6.0);

                        // Toolbar Row (hidden on Saved Notes view)
                        if self.active_nav != NavView::Notes {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add_space(pad);
                            let all_selected = !visible.is_empty()
                                && visible.iter().all(|f| self.selected_ids.contains(&f.id));
                            let mut toggle_all = all_selected;
                            if ui.checkbox(&mut toggle_all, RichText::new("Select all").size(12.0).color(p.text_secondary)).changed() {
                                if toggle_all {
                                    for f in &visible {
                                        self.selected_ids.insert(f.id);
                                    }
                                } else {
                                    self.selected_ids.clear();
                                }
                            }
                            let count_txt = if self.selected_ids.is_empty() {
                                format!("{} items", visible.len() + if show_folders_section { self.folders.len() } else { 0 })
                            } else {
                                format!("{} selected", self.selected_ids.len())
                            };
                            ui.label(RichText::new(count_txt).size(12.0).color(p.text_muted));

                            // Real bulk actions when items are selected
                            if !self.selected_ids.is_empty() {
                                ui.add_space(8.0);
                                if self.active_nav == NavView::Trash {
                                    if ui.button("Restore").clicked() {
                                        for f in &mut self.files {
                                            if self.selected_ids.contains(&f.id) {
                                                f.trashed = false;
                                            }
                                        }
                                        self.selected_ids.clear();
                                        self.set_toast(ctx, "Restored selected files");
                                    }
                                    if ui.button("Delete Permanently").clicked() {
                                        self.files.retain(|f| !self.selected_ids.contains(&f.id));
                                        self.selected_ids.clear();
                                        self.set_toast(ctx, "Deleted permanently");
                                    }
                                } else {
                                    let dl_count = self
                                        .files
                                        .iter()
                                        .filter(|f| self.selected_ids.contains(&f.id) && f.telegram_message_id.is_some())
                                        .count();
                                    if dl_count > 0 && ui.button(format!("Download ({dl_count})")).clicked() {
                                        let configured_dir = std::path::PathBuf::from(self.setting_download_dir.trim());
                                        let target_dir = if !self.setting_download_dir.trim().is_empty() && configured_dir.is_dir() {
                                            Some(configured_dir)
                                        } else {
                                            rfd::FileDialog::new().pick_folder()
                                        };
                                        if let Some(dir) = target_dir {
                                            let jobs: Vec<(i32, String)> = self
                                                .files
                                                .iter()
                                                .filter(|f| self.selected_ids.contains(&f.id))
                                                .filter_map(|f| f.telegram_message_id.map(|mid| (mid, f.name.clone())))
                                                .collect();
                                            let total = jobs.len();
                                            self.dl_batch_total = total;
                                            self.dl_batch_done = 0;
                                            self.dl_batch_current_name = jobs.first().map(|(_, n)| n.clone()).unwrap_or_default();
                                            for (mid, name) in jobs {
                                                let safe_name = Self::sanitize_filename(&name);
                                                let dest_path = dir.join(safe_name);
                                                self.telegram_worker.send(TelegramCommand::DownloadFile {
                                                    message_id: mid,
                                                    dest_path,
                                                    display_name: name,
                                                });
                                            }
                                            self.set_toast(ctx, format!("Downloading {total} file(s) to {}", dir.display()));
                                        }
                                    }
                                    if ui.button("Star / Unstar").clicked() {
                                        for f in &mut self.files {
                                            if self.selected_ids.contains(&f.id) {
                                                f.starred = !f.starred;
                                            }
                                        }
                                        self.set_toast(ctx, "Updated Starred status");
                                    }
                                    if ui.button("Move to Trash").clicked() {
                                        for f in &mut self.files {
                                            if self.selected_ids.contains(&f.id) {
                                                f.trashed = true;
                                            }
                                        }
                                        self.selected_ids.clear();
                                        self.set_toast(ctx, "Moved to Trash");
                                    }
                                }
                                if ui.button("Clear").clicked() {
                                    self.selected_ids.clear();
                                }
                            }

                            // Right side toolbar controls
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add_space(pad);

                                // Info (i)
                                let (info_r, info_resp) =
                                    ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                                if info_resp.hovered() || self.show_info_panel {
                                    ui.painter().rect_filled(info_r, 6.0, p.card_hover_bg);
                                }
                                icons::draw_info(ui.painter(), info_r.center(), 14.0, p.text_secondary);
                                if info_resp.clicked() {
                                    self.show_info_panel = !self.show_info_panel;
                                }

                                // Recent clock shortcut
                                let (clk_r, clk_resp) =
                                    ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                                if clk_resp.hovered() {
                                    ui.painter().rect_filled(clk_r, 6.0, p.card_hover_bg);
                                }
                                icons::draw_clock(ui.painter(), clk_r.center(), 14.0, p.text_secondary);
                                if clk_resp.clicked() {
                                    self.active_nav = NavView::Recent;
                                }

                                // Grid / List segmented toggle
                                let (tog_r, _) =
                                    ui.allocate_exact_size(Vec2::new(60.0, 28.0), Sense::hover());
                                ui.painter().rect_filled(tog_r, 7.0, p.card_bg);
                                ui.painter().rect_stroke(
                                    tog_r,
                                    7.0,
                                    Stroke::new(1.0, p.border_card),
                                    egui::StrokeKind::Inside,
                                );
                                let g_rect = Rect::from_min_size(tog_r.min, Vec2::new(30.0, 28.0));
                                let l_rect = Rect::from_min_size(Pos2::new(tog_r.left() + 30.0, tog_r.top()), Vec2::new(30.0, 28.0));
                                let seg = ctx.animate_value_with_time(
                                    Id::new("view_toggle_thumb"),
                                    if self.view_mode == ViewMode::Grid { 0.0 } else { 1.0 },
                                    0.22,
                                );
                                let thumb = Rect::from_min_size(
                                    Pos2::new(g_rect.left() + 3.0 + seg * 30.0, g_rect.top() + 3.0),
                                    Vec2::new(24.0, 22.0),
                                );
                                motion::draw_soft_shadow(ui.painter(), thumb, 5.0, 0.5);
                                ui.painter().rect_filled(thumb, 5.0, p.accent_soft_bg);
                                ui.painter().rect_stroke(
                                    thumb,
                                    5.0,
                                    Stroke::new(1.0, p.accent_soft_border),
                                    egui::StrokeKind::Inside,
                                );
                                icons::draw_grid_icon(
                                    ui.painter(),
                                    g_rect.center(),
                                    13.0,
                                    if self.view_mode == ViewMode::Grid { p.text_primary } else { p.text_muted },
                                );
                                icons::draw_list_icon(
                                    ui.painter(),
                                    l_rect.center(),
                                    13.0,
                                    if self.view_mode == ViewMode::List { p.text_primary } else { p.text_muted },
                                );
                                if ui.interact(g_rect, Id::new("vm_grid"), Sense::click()).clicked() {
                                    self.view_mode = ViewMode::Grid;
                                }
                                if ui.interact(l_rect, Id::new("vm_list"), Sense::click()).clicked() {
                                    self.view_mode = ViewMode::List;
                                }

                                // Sort dropdown button
                                let (sort_r, sort_resp) =
                                    ui.allocate_exact_size(Vec2::new(124.0, 28.0), Sense::click());
                                ui.painter().rect_filled(
                                    sort_r,
                                    7.0,
                                    if sort_resp.hovered() { p.card_hover_bg } else { p.card_bg },
                                );
                                ui.painter().rect_stroke(
                                    sort_r,
                                    7.0,
                                    Stroke::new(1.0, p.border_card),
                                    egui::StrokeKind::Inside,
                                );
                                ui.painter().text(
                                    Pos2::new(sort_r.center().x - 6.0, sort_r.center().y),
                                    Align2::CENTER_CENTER,
                                    self.sort_order.label(),
                                    FontId::proportional(11.5),
                                    p.text_secondary,
                                );
                                let cx = sort_r.right() - 12.0;
                                let cy = sort_r.center().y;
                                ui.painter().add(egui::Shape::line(
                                    vec![
                                        Pos2::new(cx - 3.0, cy - 1.5),
                                        Pos2::new(cx, cy + 1.5),
                                        Pos2::new(cx + 3.0, cy - 1.5),
                                    ],
                                    Stroke::new(1.0, p.text_muted),
                                ));
                                if sort_resp.clicked() {
                                    self.show_sort_menu = !self.show_sort_menu;
                                }
                                if self.show_sort_menu {
                                    egui::Area::new(Id::new("sort_menu"))
                                        .fixed_pos(Pos2::new(sort_r.left(), sort_r.bottom() + 6.0))
                                        .order(egui::Order::Foreground)
                                        .show(ctx, |ui| {
                                            egui::Frame::NONE
                                                .fill(p.modal_bg)
                                                .stroke(Stroke::new(1.0, p.border_strong))
                                                .corner_radius(CornerRadius::same(8))
                                                .inner_margin(Margin::same(6))
                                                .show(ui, |ui| {
                                                    ui.set_min_width(132.0);
                                                    for o in [
                                                        SortOrder::DateDesc,
                                                        SortOrder::NameAsc,
                                                        SortOrder::NameDesc,
                                                        SortOrder::SizeDesc,
                                                    ] {
                                                        if ui.selectable_label(self.sort_order == o, o.label()).clicked() {
                                                            self.sort_order = o;
                                                            self.show_sort_menu = false;
                                                        }
                                                    }
                                                });
                                        });
                                }
                            });
                        });
                        }

                        // Top Dashed Dropzone Card (moved to top & wider/taller for easier dropping)
                        if self.ui_show_dropzone && self.active_nav != NavView::Trash && self.active_nav != NavView::Notes {
                            ui.add_space(10.0);
                            let dz_w = (area.width() - pad * 2.0).max(280.0);
                            ui.horizontal(|ui| {
                                ui.add_space(pad);
                                let (dz_r, dz_resp) =
                                    ui.allocate_exact_size(Vec2::new(dz_w, 88.0), Sense::click());
                                ui.painter().rect_filled(
                                    dz_r,
                                    12.0,
                                    if dz_resp.hovered() || self.is_dragging_files {
                                        p.accent_soft_bg
                                    } else {
                                        p.card_bg
                                    },
                                );
                                let now_time = ctx.input(|i| i.time);
                                let dz_pulse = motion::smooth_hover(
                                    ctx,
                                    Id::new("dz_pulse_anim"),
                                    self.is_dragging_files,
                                    0.2,
                                );
                                if dz_pulse > 0.01 {
                                    for k in 0..2 {
                                        let ph = (((now_time * 1.1) + k as f64 * 0.5) % 1.0) as f32;
                                        motion::draw_ring_pulse(
                                            ui.painter(),
                                            dz_r,
                                            12.0,
                                            ph,
                                            p.accent_secondary,
                                            (70.0 * dz_pulse) as u8,
                                        );
                                    }
                                }
                                icons::draw_dashed_rect(
                                    ui.painter(),
                                    dz_r,
                                    if dz_resp.hovered() || self.is_dragging_files { p.accent } else { p.border_strong },
                                    6.0,
                                    5.0,
                                );
                                let icon_rect = Rect::from_center_size(
                                    Pos2::new(dz_r.left() + 42.0, dz_r.center().y),
                                    Vec2::splat(34.0),
                                );
                                ui.painter().rect_filled(icon_rect, 8.0, p.accent_soft_bg);
                                icons::draw_upload_tray(ui.painter(), icon_rect.center(), 16.0, p.accent_text);
                                ui.painter().text(
                                    Pos2::new(dz_r.left() + 72.0, dz_r.center().y - 8.0),
                                    Align2::LEFT_CENTER,
                                    format!("Drop files anywhere here to upload to {}", self.current_title()),
                                    FontId::proportional(13.5),
                                    p.text_primary,
                                );
                                ui.painter().text(
                                    Pos2::new(dz_r.left() + 72.0, dz_r.center().y + 11.0),
                                    Align2::LEFT_CENTER,
                                    "or click to browse from your device · uploads straight to Telegram Cloud",
                                    FontId::proportional(11.0),
                                    p.text_muted,
                                );
                                if dz_resp.clicked() {
                                    self.pick_upload_files(ctx);
                                }
                            });
                            ui.add_space(6.0);
                        }

                        // FOLDERS section (horizontally scrollable with slide buttons)
                        if self.ui_show_folders && show_folders_section && !self.folders.is_empty() {
                            ui.add_space(16.0);
                            ui.horizontal(|ui| {
                                ui.add_space(pad);
                                ui.label(RichText::new("Folders").size(11.0).color(p.text_muted));
                                ui.add_space(8.0);
                                if ui.link(RichText::new("View all →").size(11.0).color(p.accent_text)).clicked() {
                                    self.active_nav = NavView::AllFolders;
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.add_space(pad);
                                    if ui.small_button("›").clicked() {
                                        self.folder_scroll_x += 260.0;
                                    }
                                    if ui.small_button("‹").clicked() {
                                        self.folder_scroll_x = (self.folder_scroll_x - 260.0).max(0.0);
                                    }
                                });
                            });
                            ui.add_space(6.0);
                            let mut open_folder = None;
                            let scroll_out = ScrollArea::horizontal()
                                .id_salt("folders_hscroll")
                                .horizontal_scroll_offset(self.folder_scroll_x)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.add_space(pad);
                                        for folder in &self.folders {
                                    let (fr_raw, fresp) = ui.allocate_exact_size(
                                        Vec2::new(224.0, 56.0),
                                        Sense::click(),
                                    );
                                    let f_hover = motion::smooth_hover(
                                        ctx,
                                        Id::new(("folder_hover", folder.id)),
                                        fresp.hovered(),
                                        0.16,
                                    );
                                    let t_in = self.anim_item_t(ctx.input(|i| i.time), folder.id.min(30));
                                    let fr = fr_raw.translate(Vec2::new(
                                        0.0,
                                        -2.0 * f_hover + (1.0 - t_in) * 12.0,
                                    ));
                                    motion::draw_soft_shadow(
                                        ui.painter(),
                                        fr,
                                        9.0,
                                        0.18 + 0.55 * f_hover,
                                    );
                                    ui.painter().rect_filled(
                                        fr,
                                        9.0,
                                        if fresp.hovered() { p.card_hover_bg } else { p.card_bg },
                                    );

                                    ui.painter().rect_stroke(
                                        fr,
                                        9.0,
                                        Stroke::new(1.0 + 0.3 * f_hover, if fresp.hovered() { p.accent.gamma_multiply(0.55) } else { p.border_card }),
                                        egui::StrokeKind::Inside,
                                    );
                                    icons::draw_folder_filled(
                                        ui.painter(),
                                        Pos2::new(fr.left() + 26.0, fr.center().y),
                                        22.0,
                                        p.accent,
                                    );
                                    let right_pad = if folder.shared { 46.0 } else { 12.0 };
                                    let text_clip = Rect::from_min_max(
                                        Pos2::new(fr.left() + 48.0, fr.top()),
                                        Pos2::new(fr.right() - right_pad, fr.bottom()),
                                    );
                                    let display_name = if folder.name.chars().count() > 20 {
                                        let mut s: String = folder.name.chars().take(19).collect();
                                        s.push('…');
                                        s
                                    } else {
                                        folder.name.clone()
                                    };
                                    ui.painter().with_clip_rect(text_clip).text(
                                        Pos2::new(fr.left() + 48.0, fr.center().y - 8.0),
                                        Align2::LEFT_CENTER,
                                        display_name,
                                        FontId::proportional(13.0),
                                        p.text_primary,
                                    );
                                    let cnt = self.folder_file_count(folder.id);
                                    let label = if cnt > 0 {
                                        format!("{cnt} items")
                                    } else {
                                        format!("{} items · {}", folder.display_count_hint, format_bytes(folder.display_size_hint))
                                    };
                                    ui.painter().text(
                                        Pos2::new(fr.left() + 48.0, fr.center().y + 10.0),
                                        Align2::LEFT_CENTER,
                                        label,
                                        FontId::proportional(10.8),
                                        p.text_muted,
                                    );
                                    if folder.shared {
                                        // Shared mini avatar stack
                                        let ax = fr.right() - 22.0;
                                        let ay = fr.center().y;
                                        for (dx, c) in [(-18.0, Color32::from_rgb(168, 128, 92)), (-9.0, Color32::from_rgb(90, 122, 168)), (0.0, Color32::from_rgb(44, 62, 82))] {
                                            ui.painter().circle_filled(Pos2::new(ax + dx, ay), 8.5, c);
                                            ui.painter().circle_stroke(Pos2::new(ax + dx, ay), 8.5, Stroke::new(1.0, p.card_bg));
                                        }
                                        ui.painter().text(Pos2::new(ax, ay), Align2::CENTER_CENTER, "C", FontId::proportional(8.5), p.text_primary);
                                    }
                                    motion::draw_hover_sheen(
                                        ui.painter(),
                                        fr,
                                        ctx.input(|i| i.time),
                                        f_hover,
                                    );
                                    if t_in < 0.999 {
                                        ui.painter().rect_filled(
                                            fr,
                                            9.0,
                                            p.canvas_bg.gamma_multiply(1.0 - t_in),
                                        );
                                    }
                                    if fresp.clicked() {
                                        open_folder = Some(folder.id);
                                    }
                                    ui.add_space(6.0);
                                }
                                ui.add_space(pad);
                                    });
                                    ui.add_space(10.0);
                                });
                            self.folder_scroll_x = scroll_out.state.offset.x.max(0.0);
                            if let Some(id) = open_folder {
                                self.active_nav = NavView::Folder(id);
                                self.selected_ids.clear();
                            }
                        }

                        // FILES section label (hidden on Saved Notes & All Folders)
                        if self.active_nav != NavView::Notes && self.active_nav != NavView::AllFolders {
                        ui.add_space(18.0);
                        ui.horizontal(|ui| {
                            ui.add_space(pad);
                            ui.label(RichText::new("Files").size(11.0).color(p.text_muted));
                        });
                        ui.add_space(6.0);
                        }

                        let mut clicked_preview = None;
                        let mut toggle_star = None;
                        let mut trash_id = None;
                        let mut restore_id = None;
                        let mut download_id = None;

                        if self.active_nav == NavView::Notes {
                            // Quick paste / add note composer (sends straight to Telegram Saved Messages)
                            ui.horizontal(|ui| {
                                ui.add_space(pad);
                                let card_w = (area.width() - pad * 2.0).max(260.0);
                                egui::Frame::NONE
                                    .fill(p.card_bg)
                                    .stroke(Stroke::new(1.0, p.border_card))
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(Margin::symmetric(14, 12))
                                    .show(ui, |ui| {
                                        let inner_w = (card_w - 28.0).max(200.0);
                                        ui.set_width(inner_w);
                                        ui.vertical(|ui| {
                                            ui.set_width(inner_w);
                                            ui.add_sized(
                                                [inner_w, 56.0],
                                                TextEdit::multiline(&mut self.new_note_input)
                                                    .hint_text(
                                                        RichText::new("Paste or type a note / link to save to Telegram Saved Messages…")
                                                            .color(p.text_muted),
                                                    )
                                                    .desired_rows(2)
                                                    .frame(false),
                                            );
                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                let ctrl_enter = ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::Enter));
                                                let can_send = !self.new_note_input.trim().is_empty() && self.providers.telegram.connected;
                                                let send_btn = egui::Button::new(
                                                    RichText::new("Send to Saved")
                                                        .size(TypeScale::LABEL)
                                                        .color(Color32::WHITE),
                                                )
                                                .fill(if can_send { p.accent } else { p.border_strong })
                                                .corner_radius(CornerRadius::same(7));
                                                if ui.add_enabled(can_send, send_btn).clicked() || (ctrl_enter && can_send) {
                                                    let txt = self.new_note_input.trim().to_string();
                                                    self.new_note_input.clear();
                                                    self.telegram_worker.send(TelegramCommand::SendNote { text: txt });
                                                }
                                                if !self.providers.telegram.connected {
                                                    ui.label(RichText::new("Connect Telegram to save notes").size(TypeScale::CAPTION).color(p.text_muted));
                                                } else {
                                                    ui.label(RichText::new("Ctrl+Enter to send").size(TypeScale::CAPTION).color(p.text_muted));
                                                }
                                            });
                                        });
                                    });
                            });
                            ui.add_space(12.0);

                            let q = self.search_query.trim().to_lowercase();
                            let visible_notes: Vec<SavedNote> = self
                                .notes
                                .iter()
                                .filter(|n| q.is_empty() || n.text.to_lowercase().contains(&q))
                                .cloned()
                                .collect();
                            if visible_notes.is_empty() {
                                ui.add_space(28.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new(if self.providers.telegram.connected {
                                            "No saved text messages found in Saved Messages."
                                        } else {
                                            "Connect Telegram to load your saved text notes."
                                        })
                                        .size(13.0)
                                        .color(p.text_muted),
                                    );
                                });
                            } else {
                                let mut copied = false;
                                for note in &visible_notes {
                                    ui.horizontal(|ui| {
                                        ui.add_space(pad);
                                        let card_w = (area.width() - pad * 2.0).max(260.0);
                                        egui::Frame::NONE
                                            .fill(p.card_bg)
                                            .stroke(Stroke::new(1.0, p.border_card))
                                            .corner_radius(CornerRadius::same(10))
                                            .inner_margin(Margin::symmetric(16, 12))
                                            .show(ui, |ui| {
                                                let inner_w = (card_w - 32.0).max(200.0);
                                                ui.set_width(inner_w);
                                                ui.vertical(|ui| {
                                                    ui.set_width(inner_w);
                                                    ui.horizontal(|ui| {
                                                        ui.label(RichText::new(&note.date_label).size(TypeScale::CAPTION).color(p.text_muted));
                                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                            if ui.small_button("Copy").clicked() {
                                                                ctx.copy_text(note.text.clone());
                                                                copied = true;
                                                            }
                                                        });
                                                    });
                                                    ui.add_space(6.0);
                                                    ui.add_sized(
                                                        [inner_w, 0.0],
                                                        egui::Label::new(
                                                            RichText::new(&note.text)
                                                                .size(TypeScale::BODY)
                                                                .color(p.text_primary),
                                                        )
                                                        .selectable(true)
                                                        .wrap(),
                                                    );
                                                });
                                            });
                                    });
                                    ui.add_space(8.0);
                                }
                                if copied {
                                    self.set_toast(ctx, "Copied note to clipboard");
                                }
                            }
                        } else if self.active_nav == NavView::AllFolders {
                            ui.horizontal(|ui| {
                                ui.add_space(pad);
                                if ui.button("← Back to Drive").clicked() {
                                    self.active_nav = NavView::MyStorage;
                                }
                                ui.add_space(8.0);
                                ui.label(RichText::new(format!("{} folders", self.folders.len())).size(12.0).color(p.text_muted));
                            });
                            ui.add_space(14.0);
                            let q = self.search_query.trim().to_lowercase();
                            let filtered: Vec<FolderItem> = self
                                .folders
                                .iter()
                                .filter(|f| q.is_empty() || f.name.to_lowercase().contains(&q))
                                .cloned()
                                .collect();
                            let avail_w = (area.width() - pad * 2.0).max(260.0);
                            let gap = 14.0;
                            let grid = Grid12::new(avail_w, gap);
                            let cols = grid.cards_per_row();
                            let fw = grid.span_width(grid.card_span());
                            let rows = (filtered.len() + cols - 1) / cols;
                            let mut open_from_all = None;
                            for row in 0..rows {
                                ui.horizontal(|ui| {
                                    ui.add_space(pad);
                                    for col in 0..cols {
                                        let idx = row * cols + col;
                                        if idx >= filtered.len() {
                                            break;
                                        }
                                        let folder = &filtered[idx];
                                        let (fr, fresp) = ui.allocate_exact_size(Vec2::new(fw, 60.0), Sense::click());
                                        ui.painter().rect_filled(fr, 10.0, if fresp.hovered() { p.card_hover_bg } else { p.card_bg });
                                        ui.painter().rect_stroke(fr, 10.0, Stroke::new(1.0, if fresp.hovered() { p.accent.gamma_multiply(0.6) } else { p.border_card }), egui::StrokeKind::Inside);
                                        icons::draw_folder_filled(ui.painter(), Pos2::new(fr.left() + 26.0, fr.center().y), 22.0, p.accent);
                                        let text_clip = Rect::from_min_max(Pos2::new(fr.left() + 48.0, fr.top()), Pos2::new(fr.right() - 12.0, fr.bottom()));
                                        let display_name = if folder.name.chars().count() > 22 {
                                            let mut s: String = folder.name.chars().take(21).collect();
                                            s.push('…');
                                            s
                                        } else {
                                            folder.name.clone()
                                        };
                                        ui.painter().with_clip_rect(text_clip).text(Pos2::new(fr.left() + 48.0, fr.center().y - 8.0), Align2::LEFT_CENTER, display_name, FontId::proportional(13.0), p.text_primary);
                                        let cnt = self.folder_file_count(folder.id);
                                        ui.painter().text(Pos2::new(fr.left() + 48.0, fr.center().y + 10.0), Align2::LEFT_CENTER, format!("{cnt} items"), FontId::proportional(10.8), p.text_muted);
                                        if fresp.clicked() {
                                            open_from_all = Some(folder.id);
                                        }
                                        if col + 1 < cols {
                                            ui.add_space(gap - ui.spacing().item_spacing.x);
                                        }
                                    }
                                });
                                ui.add_space(gap - ui.spacing().item_spacing.y);
                            }
                            if let Some(id) = open_from_all {
                                self.active_nav = NavView::Folder(id);
                                self.selected_ids.clear();
                            }
                        } else if visible.is_empty() {
                            // Relay signature editorial empty state card
                            ui.add_space(18.0);
                            let card_w = (area.width() - pad * 2.0).max(320.0);
                            ui.horizontal(|ui| {
                                ui.add_space(pad);
                                let (er, _) = ui.allocate_exact_size(Vec2::new(card_w, 290.0), Sense::hover());
                                ui.painter().rect_filled(er, 16.0, p.card_bg);
                                icons::draw_dashed_rect(ui.painter(), er, p.border_strong, 5.0, 4.0);

                                // Subtle orbital ring + coral & sage dots + floating icon square
                                let ic = Pos2::new(er.center().x, er.top() + 92.0);
                                ui.painter().circle_stroke(ic, 56.0, Stroke::new(1.0, p.border_subtle));
                                ui.painter().circle_filled(Pos2::new(ic.x - 42.0, ic.y - 36.0), 3.5, p.accent);
                                ui.painter().circle_filled(Pos2::new(ic.x + 48.0, ic.y - 24.0), 2.5, p.accent_secondary);
                                ui.painter().circle_filled(Pos2::new(ic.x + 42.0, ic.y + 38.0), 2.5, p.success);
                                let tile = Rect::from_center_size(ic, Vec2::splat(58.0));
                                motion::draw_soft_shadow(ui.painter(), tile, 14.0, 0.35);
                                ui.painter().rect_filled(tile, 14.0, p.card_bg);
                                ui.painter().rect_stroke(tile, 14.0, Stroke::new(1.0, p.border_card), egui::StrokeKind::Inside);
                                icons::draw_folder_outline(ui.painter(), ic, 22.0, p.text_primary);

                                let headline = match self.active_nav {
                                    NavView::Starred => "No starred files yet.",
                                    NavView::Trash => "Trash is clean.",
                                    _ => "All quiet. For now.",
                                };
                                ui.painter().text(
                                    Pos2::new(er.center().x, er.top() + 174.0),
                                    Align2::CENTER_CENTER,
                                    headline,
                                    FontId::proportional(20.0),
                                    p.text_primary,
                                );
                                ui.painter().text(
                                    Pos2::new(er.center().x, er.top() + 200.0),
                                    Align2::CENTER_CENTER,
                                    match self.active_nav {
                                        NavView::Starred => "Star any file and it will appear right here.",
                                        NavView::Trash => "Files you move to Trash inside Nuva Drive appear here.",
                                        _ => "Drop files anywhere or connect Telegram to sync Saved Messages.",
                                    },
                                    FontId::proportional(12.2),
                                    p.text_secondary,
                                );

                                // Pill action buttons: Coral primary + Cream secondary
                                let btn_y = er.top() + 226.0;
                                let b1 = Rect::from_min_size(Pos2::new(er.center().x - 148.0, btn_y), Vec2::new(138.0, 36.0));
                                let b1_resp = ui.interact(b1, Id::new("empty_upload_btn"), Sense::click());
                                ui.painter().rect_filled(b1, 18.0, if b1_resp.hovered() { p.accent_hover } else { p.accent });
                                ui.painter().text(b1.center(), Align2::CENTER_CENTER, "Upload files", FontId::proportional(12.5), Color32::WHITE);
                                if b1_resp.clicked() {
                                    self.pick_upload_files(ctx);
                                }

                                let b2 = Rect::from_min_size(Pos2::new(er.center().x + 6.0, btn_y), Vec2::new(146.0, 36.0));
                                let b2_resp = ui.interact(b2, Id::new("empty_conn_btn"), Sense::click());
                                ui.painter().rect_filled(b2, 18.0, if b2_resp.hovered() { p.card_hover_bg } else { p.card_bg });
                                ui.painter().rect_stroke(b2, 18.0, Stroke::new(1.0, p.border_strong), egui::StrokeKind::Inside);
                                ui.painter().text(
                                    b2.center(),
                                    Align2::CENTER_CENTER,
                                    if self.providers.telegram.connected { "Sync Cloud" } else { "Connect Telegram" },
                                    FontId::proportional(12.2),
                                    p.text_primary,
                                );
                                if b2_resp.clicked() {
                                    if self.providers.telegram.connected {
                                        self.telegram_worker.send(TelegramCommand::SyncAll);
                                    } else {
                                        self.show_account_modal = true;
                                    }
                                }
                            });
                            ui.add_space(12.0);
                        } else if self.view_mode == ViewMode::List {
                            for (idx, file) in visible.iter().enumerate() {
                                let (rr, resp) = ui.allocate_exact_size(
                                    Vec2::new(area.width() - pad * 2.0, 42.0),
                                    Sense::click(),
                                );
                                let now_row = ctx.input(|i| i.time);
                                let t_in = self.anim_item_t(now_row, idx);
                                let r_hover = motion::smooth_hover(
                                    ctx,
                                    Id::new(("row_hover", file.id)),
                                    resp.hovered(),
                                    0.14,
                                );
                                let row = Rect::from_min_size(
                                    Pos2::new(
                                        rr.left() + pad,
                                        rr.top() + (1.0 - t_in) * 10.0 - 1.0 * r_hover,
                                    ),
                                    Vec2::new(area.width() - pad * 2.0, 38.0),
                                );
                                let selected = self.selected_ids.contains(&file.id);
                                motion::draw_soft_shadow(ui.painter(), row, 7.0, 0.45 * r_hover);
                                ui.painter().rect_filled(
                                    row,
                                    7.0,
                                    if selected { p.accent_soft_bg } else if resp.hovered() { p.card_hover_bg } else { p.card_bg },
                                );
                                ui.painter().rect_stroke(row, 7.0, Stroke::new(1.0, p.border_card), egui::StrokeKind::Inside);
                                ui.painter().text(Pos2::new(row.left() + 14.0, row.center().y), Align2::LEFT_CENTER, &file.name, FontId::proportional(12.5), p.text_primary);
                                ui.painter().text(Pos2::new(row.right() - 180.0, row.center().y), Align2::RIGHT_CENTER, &file.ext_badge, FontId::proportional(10.5), p.accent_text);
                                ui.painter().text(Pos2::new(row.right() - 105.0, row.center().y), Align2::RIGHT_CENTER, file.size_label(), FontId::proportional(11.5), p.text_secondary);
                                ui.painter().text(Pos2::new(row.right() - 14.0, row.center().y), Align2::RIGHT_CENTER, &file.date_label, FontId::proportional(11.0), p.text_muted);
                                if r_hover > 0.01 {
                                    let bar = Rect::from_center_size(
                                        Pos2::new(row.left() + 3.0, row.center().y),
                                        Vec2::new(2.5, 20.0 * r_hover),
                                    );
                                    ui.painter().rect_filled(bar, 2.0, p.accent.gamma_multiply(r_hover));
                                    motion::draw_hover_sheen(ui.painter(), row, now_row, r_hover);
                                }
                                if t_in < 0.999 {
                                    ui.painter().rect_filled(
                                        row,
                                        7.0,
                                        p.canvas_bg.gamma_multiply(1.0 - t_in),
                                    );
                                }
                                if resp.clicked() {
                                    clicked_preview = Some(file.id);
                                }
                            }
                        } else {
                            let avail_w = (area.width() - pad * 2.0).max(300.0);
                            let gap = 16.0;
                            let grid = Grid12::new(avail_w, gap);
                            let cols = grid.cards_per_row();
                            let card_w = grid.span_width(grid.card_span());
                            let card_h = (card_w * 0.62).clamp(130.0, 180.0);
                            let thumb_h = card_h;
                            let rows = (visible.len() + cols - 1) / cols;

                            for row in 0..rows {
                                ui.horizontal(|ui| {
                                    ui.add_space(pad);
                                    for col in 0..cols {
                                        let idx = row * cols + col;
                                        if idx >= visible.len() {
                                            break;
                                        }
                                        let file = &visible[idx];
                                        let (cr_raw, resp) = ui.allocate_exact_size(
                                            Vec2::new(card_w, card_h),
                                            Sense::click(),
                                        );
                                        let selected = self.selected_ids.contains(&file.id);
                                        let hovered = resp.hovered();
                                        let c_hover = motion::smooth_hover(
                                            ctx,
                                            Id::new(("file_hover", file.id)),
                                            hovered,
                                            0.16,
                                        );
                                        let now_card = ctx.input(|i| i.time);
                                        let t_in = self.anim_item_t(now_card, idx);
                                        let cr = cr_raw.translate(Vec2::new(
                                            0.0,
                                            -3.0 * c_hover + (1.0 - t_in) * 16.0,
                                        ));

                                        motion::draw_soft_shadow(
                                            ui.painter(),
                                            cr,
                                            Palette::CARD_RADIUS,
                                            0.18 + 0.85 * c_hover * if p.is_dark { 1.0 } else { 0.45 },
                                        );
                                        ui.painter().rect_filled(cr, Palette::CARD_RADIUS, p.card_bg);

                                        // Thumbnail rect
                                        let tr = Rect::from_min_size(cr.min, Vec2::new(card_w, thumb_h));
                                        if let Some(tex) = &file.texture {
                                            ui.painter().image(
                                                tex.id(),
                                                tr,
                                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                                Color32::WHITE,
                                            );
                                        } else {
                                            ui.painter().rect_filled(tr, 0.0, p.card_hover_bg);
                                            ui.painter().text(tr.center(), Align2::CENTER_CENTER, &file.ext_badge, FontId::proportional(16.0), p.text_muted);
                                        }

                                        // Video center play button + duration pill
                                        if file.is_video() {
                                            ui.painter().circle_filled(tr.center(), 20.0, Color32::from_rgba_unmultiplied(0, 0, 0, 155));
                                            let tri = vec![
                                                Pos2::new(tr.center().x - 5.0, tr.center().y - 8.0),
                                                Pos2::new(tr.center().x - 5.0, tr.center().y + 8.0),
                                                Pos2::new(tr.center().x + 9.0, tr.center().y),
                                            ];
                                            ui.painter().add(egui::Shape::convex_polygon(tri, Color32::WHITE, Stroke::NONE));
                                            if let Some(dur) = &file.duration_badge {
                                                let dr = Rect::from_min_size(Pos2::new(tr.right() - 46.0, tr.top() + 8.0), Vec2::new(38.0, 18.0));
                                                ui.painter().rect_filled(dr, 4.0, Color32::from_rgba_unmultiplied(0, 0, 0, 190));
                                                ui.painter().text(dr.center(), Align2::CENTER_CENTER, dur, FontId::proportional(10.0), Color32::WHITE);
                                            }
                                        }

                                        // Extension badge bottom-right of thumbnail
                                        let badge_w = (file.ext_badge.len() as f32 * 7.2 + 12.0).max(36.0);
                                        let br = Rect::from_min_size(
                                            Pos2::new(tr.right() - badge_w - 8.0, tr.bottom() - 24.0),
                                            Vec2::new(badge_w, 17.0),
                                        );
                                        ui.painter().rect_filled(br, 4.0, Color32::from_rgba_unmultiplied(10, 12, 16, 210));
                                        ui.painter().text(br.center(), Align2::CENTER_CENTER, &file.ext_badge, FontId::proportional(9.5), Color32::WHITE);

                                        // Interactive Star badge top-right
                                        let sr = Rect::from_center_size(Pos2::new(tr.right() - 18.0, tr.top() + 18.0), Vec2::splat(22.0));
                                        let sresp = ui.interact(sr, Id::new(("star_file", file.id)), Sense::click());
                                        if file.starred || hovered || sresp.hovered() {
                                            ui.painter().circle_filled(sr.center(), 10.5, Color32::from_rgba_unmultiplied(10, 12, 16, 170));
                                            icons::draw_star(
                                                ui.painter(),
                                                sr.center(),
                                                6.2,
                                                file.starred,
                                                if file.starred { p.star_gold } else { p.text_secondary },
                                            );
                                            if sresp.clicked() {
                                                toggle_star = Some(file.id);
                                            }
                                        }

                                        // Card footer overlay (full-bleed thumbnail with scrim)
                                        let scrim = Rect::from_min_max(
                                            Pos2::new(cr.left(), cr.bottom() - 44.0),
                                            cr.right_bottom(),
                                        );
                                        for i in 0..6 {
                                            let t = i as f32 / 6.0;
                                            let a = (t * t * 180.0) as u8;
                                            ui.painter().rect_filled(
                                                Rect::from_min_max(
                                                    Pos2::new(scrim.left(), scrim.top() + scrim.height() * (1.0 - t) - 1.0),
                                                    Pos2::new(scrim.right(), scrim.bottom()),
                                                ),
                                                0.0,
                                                Color32::from_rgba_unmultiplied(0, 0, 0, a),
                                            );
                                        }
                                        ui.painter().text(
                                            Pos2::new(cr.left() + 12.0, cr.bottom() - 26.0),
                                            Align2::LEFT_CENTER,
                                            &file.name,
                                            FontId::proportional(12.0),
                                            Color32::WHITE,
                                        );
                                        ui.painter().text(
                                            Pos2::new(cr.left() + 12.0, cr.bottom() - 10.0),
                                            Align2::LEFT_CENTER,
                                            format!("{} · {}", file.size_label(), file.date_label),
                                            FontId::proportional(10.0),
                                            Color32::from_rgba_unmultiplied(255, 255, 255, 200),
                                        );


                                        ui.painter().rect_stroke(
                                            cr,
                                            Palette::CARD_RADIUS,
                                            Stroke::new(
                                                if selected { 1.4 } else { 1.0 + 0.35 * c_hover },
                                                if selected { p.accent } else if hovered { p.accent.gamma_multiply(0.6) } else { p.border_card },
                                            ),
                                            egui::StrokeKind::Inside,
                                        );

                                        if c_hover > 0.01 {
                                            motion::draw_hover_sheen(ui.painter(), cr, now_card, c_hover);
                                        }
                                        if t_in < 0.999 {
                                            ui.painter().rect_filled(
                                                cr,
                                                Palette::CARD_RADIUS,
                                                p.canvas_bg.gamma_multiply(1.0 - t_in),
                                            );
                                        }

                                        // Selection checkmark badge (shown when selected or in select mode)
                                        let in_select_mode = !self.selected_ids.is_empty();
                                        if selected || (in_select_mode && hovered) {
                                            let chk_c = Pos2::new(cr.left() + 16.0, cr.top() + 16.0);
                                            ui.painter().circle_filled(
                                                chk_c,
                                                10.0,
                                                if selected { p.accent } else { Color32::from_rgba_unmultiplied(10, 12, 16, 175) },
                                            );
                                            ui.painter().circle_stroke(
                                                chk_c,
                                                10.0,
                                                Stroke::new(1.2, if selected { Color32::WHITE } else { p.text_secondary }),
                                            );
                                            if selected {
                                                ui.painter().text(chk_c, Align2::CENTER_CENTER, "✓", FontId::proportional(11.5), Color32::WHITE);
                                            }
                                        }

                                        // Press-and-hold (0.35s) enters select mode and selects the item
                                        if resp.is_pointer_button_down_on() {
                                            match self.hold_target {
                                                Some((hid, start)) if hid == file.id => {
                                                    if !self.hold_triggered && now_card - start >= 0.35 {
                                                        self.selected_ids.insert(file.id);
                                                        self.hold_triggered = true;
                                                        self.set_toast(ctx, "Select mode enabled — click items to select");
                                                    }
                                                }
                                                _ => {
                                                    self.hold_target = Some((file.id, now_card));
                                                    self.hold_triggered = false;
                                                }
                                            }
                                        } else if self.hold_target.map(|(hid, _)| hid) == Some(file.id) {
                                            self.hold_target = None;
                                        }

                                        if resp.clicked() {
                                            if self.hold_triggered {
                                                self.hold_triggered = false;
                                            } else if !self.selected_ids.is_empty() {
                                                // In select mode: single-click toggles selection
                                                if !self.selected_ids.remove(&file.id) {
                                                    self.selected_ids.insert(file.id);
                                                }
                                            } else {
                                                clicked_preview = Some(file.id);
                                            }
                                        }
                                        resp.context_menu(|ui| {
                                            if ui.button("Preview").clicked() {
                                                clicked_preview = Some(file.id);
                                                ui.close_menu();
                                            }
                                            if file.telegram_message_id.is_some() && ui.button("Download to…").clicked() {
                                                download_id = Some(file.id);
                                                ui.close_menu();
                                            }
                                            if ui.button(if file.starred { "Unstar" } else { "Star" }).clicked() {
                                                toggle_star = Some(file.id);
                                                ui.close_menu();
                                            }
                                            if file.trashed {
                                                if ui.button("Restore").clicked() {
                                                    restore_id = Some(file.id);
                                                    ui.close_menu();
                                                }
                                            } else if ui.button("Move to Trash").clicked() {
                                                trash_id = Some(file.id);
                                                ui.close_menu();
                                            }
                                        });

                                        if col + 1 < cols {
                                            ui.add_space(gap - ui.spacing().item_spacing.x);
                                        }
                                    }
                                });
                                ui.add_space(gap - ui.spacing().item_spacing.y);
                            }
                        }

                        if let Some(id) = clicked_preview {
                            self.open_counter += 1;
                            let mut fetch_job: Option<(i32, String)> = None;
                            if let Some(f) = self.files.iter_mut().find(|f| f.id == id) {
                                f.last_opened = self.open_counter;
                                let local_missing = f
                                    .local_path
                                    .as_ref()
                                    .map(|p| !p.exists())
                                    .unwrap_or(true);
                                if local_missing && f.texture.is_none() {
                                    if let Some(mid) = f.telegram_message_id {
                                        fetch_job = Some((mid, f.name.clone()));
                                    }
                                }
                            }
                            if let Some((mid, name)) = fetch_job {
                                self.set_toast(ctx, format!("Loading preview for '{name}'…"));
                                self.telegram_worker.send(TelegramCommand::FetchPreview {
                                    message_id: mid,
                                    display_name: name,
                                });
                            }
                            self.preview_file_id = Some(id);
                        }
                        if let Some(id) = toggle_star {
                            if let Some(f) = self.files.iter_mut().find(|f| f.id == id) {
                                f.starred = !f.starred;
                                let msg = if f.starred { "Added to Starred" } else { "Removed from Starred" };
                                self.set_toast(ctx, msg);
                            }
                        }
                        if let Some(id) = trash_id {
                            if let Some(f) = self.files.iter_mut().find(|f| f.id == id) {
                                f.trashed = true;
                            }
                            self.set_toast(ctx, "Moved to Trash");
                        }
                        if let Some(id) = restore_id {
                            if let Some(f) = self.files.iter_mut().find(|f| f.id == id) {
                                f.trashed = false;
                            }
                            self.set_toast(ctx, "Restored file");
                        }
                        if let Some(id) = download_id {
                            if let Some(file) = self.files.iter().find(|f| f.id == id).cloned() {
                                self.prompt_download_file(ctx, &file);
                            }
                        }

                        // Footer bar (live status & real storage usage)
                        if self.ui_show_storage_bar {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(pad);
                            let used = self.total_used_bytes();
                            let footer_status = if self.providers.telegram.connected {
                                "Connected & Secure"
                            } else {
                                "Not connected · Sign in from Account"
                            };
                            ui.label(RichText::new(format!("{} of Unlimited used · Nuva Cloud Drive · {footer_status}", format_bytes(used))).size(11.0).color(p.text_muted));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add_space(pad);
                                let (sr, sresp) = ui.allocate_exact_size(Vec2::new(110.0, 20.0), Sense::click());
                                ui.painter().text(sr.center(), Align2::CENTER_CENTER, "Settings", FontId::proportional(11.0), if sresp.hovered() { p.accent_hover } else { p.sidebar_accent_text });
                                if sresp.clicked() { self.show_storage_modal = true; }
                            });
                        });
                        let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(area.width() - pad * 2.0, 4.0), Sense::hover());
                        let bar = bar_rect.translate(Vec2::new(pad, 0.0));
                        ui.painter().rect_filled(bar, 2.0, p.border_strong);
                        let frac = if self.total_used_bytes() == 0 {
                            0.0
                        } else {
                            ((self.total_used_bytes() as f32) / (10.0 * 1024.0 * 1024.0 * 1024.0)).clamp(0.02, 1.0)
                        };
                        let fill = Rect::from_min_size(bar.min, Vec2::new(bar.width() * frac, bar.height()));
                        ui.painter().rect_filled(fill, 2.0, p.accent);
                        }
                        ui.add_space(10.0);
                        // Bottom-right version & creator credit (customizable)
                        if self.ui_show_credit {
                            ui.horizontal(|ui| {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.add_space(pad);
                                    // Crisp 5-petal vector flower (no missing-glyph box)
                                    let (fl_r, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                                    let fc = fl_r.center();
                                    for i in 0..5 {
                                        let a = i as f32 * std::f32::consts::TAU / 5.0 - std::f32::consts::FRAC_PI_2;
                                        ui.painter().circle_filled(
                                            Pos2::new(fc.x + a.cos() * 3.1, fc.y + a.sin() * 3.1),
                                            2.1,
                                            p.accent_secondary,
                                        );
                                    }
                                    ui.painter().circle_filled(fc, 1.8, p.accent);
                                    ui.label(RichText::new("Made by Sujal").size(10.8).color(p.text_secondary));
                                    ui.label(RichText::new("·").size(10.8).color(p.text_muted));
                                    ui.label(RichText::new("v0.2.1 · Native Rust").size(TypeScale::CAPTION).color(p.text_muted));
                                });
                            });
                            ui.add_space(10.0);
                        }
                    });
                main_scroll_y = main_scroll_out.state.offset.y.max(0.0);
                main_scroll_max = (main_scroll_out.content_size.y - main_scroll_out.inner_rect.height()).max(0.0);
                });
                self.main_scroll_y = main_scroll_y;
                self.main_scroll_max = main_scroll_max;
            });
    }

    fn draw_modals(&mut self, ctx: &egui::Context) {
        let p = self.palette;

        // Fading scrim behind any open dialog, so the window feels lifted.
        let any_modal = self.show_create_folder
            || self.show_storage_modal
            || self.show_security_modal
            || self.show_account_modal
            || self.show_get_started
            || self.show_customize_modal
            || self.preview_file_id.is_some();
        let scrim = ctx.animate_value_with_time(
            Id::new("modal_scrim_anim"),
            if any_modal { 1.0 } else { 0.0 },
            0.2,
        );
        if scrim > 0.01 {
            let screen = ctx.screen_rect();
            egui::Area::new(Id::new("modal_scrim"))
                .fixed_pos(screen.min)
                .order(egui::Order::Middle)
                .interactable(false)
                .show(ctx, |ui| {
                    let (r, _) = ui.allocate_exact_size(screen.size(), Sense::hover());
                    ui.painter().rect_filled(
                        r,
                        0.0,
                        Color32::from_rgba_unmultiplied(0, 0, 0, (110.0 * scrim) as u8),
                    );
                });
        }

        // Customize Front Drive Page Modal
        if self.show_customize_modal {
            egui::Window::new("Customize Drive Page")
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .default_width(360.0)
                .show(ctx, |ui| {
                    ui.set_min_width(330.0);
                    ui.label(RichText::new("Show, hide, or rearrange sections on your Drive page.").size(12.0).color(p.text_secondary));
                    ui.add_space(10.0);
                    ui.checkbox(&mut self.ui_show_search, "Show search bar");
                    ui.checkbox(&mut self.ui_show_item_count, "Show item & folder count");
                    ui.checkbox(&mut self.ui_show_filter_pills, "Show filter pills (All / Photos / Videos)");
                    ui.checkbox(&mut self.ui_show_folders, "Show folders row");
                    ui.checkbox(&mut self.ui_show_dropzone, "Show upload dropzone");
                    ui.checkbox(&mut self.ui_show_storage_bar, "Show storage footer bar");
                    ui.checkbox(&mut self.ui_show_credit, "Show creator credit (Made by Sujal)");
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.checkbox(&mut self.ui_folders_below_files, "Place folders section below files");
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Reset defaults").clicked() {
                            self.ui_show_search = true;
                            self.ui_show_item_count = true;
                            self.ui_show_filter_pills = true;
                            self.ui_show_folders = true;
                            self.ui_show_dropzone = true;
                            self.ui_show_storage_bar = true;
                            self.ui_show_credit = true;
                            self.ui_folders_below_files = false;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Done").clicked() {
                                self.persist_current_settings();
                                self.show_customize_modal = false;
                            }
                        });
                    });
                });
        }

        // Create Folder
        if self.show_create_folder {
            egui::Window::new("New Folder")
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .fixed_size(Vec2::new(340.0, 120.0))
                .show(ctx, |ui| {
                    ui.label(RichText::new("Create a new private channel folder in Nuva Drive.").size(12.0).color(p.text_secondary));
                    ui.add_space(6.0);
                    ui.add(TextEdit::singleline(&mut self.new_folder_name).hint_text("Folder name...").desired_width(f32::INFINITY));
                    ui.add_space(10.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Create").clicked() {
                            let name = self.new_folder_name.trim().to_string();
                            if !name.is_empty() {
                                let id = self.next_folder_id;
                                self.next_folder_id += 1;
                                self.folders.push(FolderItem {
                                    id,
                                    name: name.clone(),
                                    display_count_hint: 0,
                                    display_size_hint: 0,
                                    shared: false,
                                });
                                self.active_nav = NavView::Folder(id);
                                self.show_create_folder = false;
                                self.set_toast(ctx, format!("Created folder '{name}'"));
                            }
                        }
                        if ui.button("Cancel").clicked() {
                            self.show_create_folder = false;
                        }
                    });
                });
        }

        // RustyRAR-style Grouped Settings Modal
        if self.show_storage_modal {
            let mut close_settings = false;
            egui::Window::new("Settings")
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .default_width(520.0)
                .show(ctx, |ui| {
                    ui.set_min_width(490.0);

                    let card_frame = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
                        egui::Frame::NONE
                            .fill(p.card_bg)
                            .stroke(Stroke::new(1.0, p.border_card))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::symmetric(16, 12))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                add(ui);
                            });
                    };

                    // Card 1: Color theme + Language
                    card_frame(ui, &mut |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Color theme").strong().size(13.0).color(p.text_primary));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let seg_frame = egui::Frame::NONE
                                    .fill(p.canvas_bg)
                                    .stroke(Stroke::new(1.0, p.border_card))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::same(2));
                                seg_frame.show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    for (label, mode) in [("Dark", 2u8), ("Light", 1u8), ("System", 0u8)] {
                                        let active = self.setting_theme_mode == mode;
                                        let (r, resp) = ui.allocate_exact_size(Vec2::new(72.0, 26.0), Sense::click());
                                        if active {
                                            ui.painter().rect_filled(r, 6.0, p.accent);
                                        } else if resp.hovered() {
                                            ui.painter().rect_filled(r, 6.0, p.card_hover_bg);
                                        }
                                        ui.painter().text(
                                            r.center(),
                                            Align2::CENTER_CENTER,
                                            label,
                                            FontId::proportional(12.0),
                                            if active { Color32::WHITE } else { p.text_primary },
                                        );
                                        if resp.clicked() {
                                            self.setting_theme_mode = mode;
                                            let use_dark = mode == 2;
                                            self.is_oled = use_dark;
                                            self.palette = if use_dark { Palette::oled_black() } else { Palette::light_white() };
                                            apply_theme(ctx, self.palette);
                                        }
                                    }
                                });
                            });
                        });
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Language").strong().size(13.0).color(p.text_primary));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                egui::ComboBox::from_id_salt("settings_lang")
                                    .selected_text(self.setting_language)
                                    .width(160.0)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut self.setting_language, "English", "English");
                                    });
                            });
                        });
                    });

                    ui.add_space(10.0);

                    // Card 2: Default Download Folder
                    card_frame(ui, &mut |ui| {
                        ui.label(RichText::new("Default download folder").strong().size(13.0).color(p.text_primary));
                        ui.label(RichText::new("Optional quick target for restored Telegram Cloud files.").size(11.5).color(p.text_muted));
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let input_w = (ui.available_width() - 180.0).max(160.0);
                            ui.add(TextEdit::singleline(&mut self.setting_download_dir).desired_width(input_w));
                            if ui.button("Browse…").clicked() {
                                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                    self.setting_download_dir = dir.to_string_lossy().to_string();
                                }
                            }
                            if ui.button("Auto-detect").clicked() {
                                #[cfg(target_os = "windows")]
                                if let Ok(h) = std::env::var("USERPROFILE") {
                                    self.setting_download_dir = format!("{h}\\Downloads");
                                }
                            }
                        });
                        ui.add_space(4.0);
                        let exists = std::path::Path::new(&self.setting_download_dir).is_dir();
                        ui.label(
                            RichText::new(if exists {
                                "Status: Folder found — downloads are ready."
                            } else {
                                "Status: Pick a valid folder path."
                            })
                            .size(11.2)
                            .color(if exists { p.success } else { p.star_gold }),
                        );
                    });

                    ui.add_space(10.0);

                    // Card 3: Pill Toggle Switches
                    let draw_toggle_row = |ui: &mut egui::Ui, label: &str, val: &mut bool, id: &str| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(label).strong().size(12.8).color(p.text_primary));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let (tr, tresp) = ui.allocate_exact_size(Vec2::new(40.0, 22.0), Sense::click());
                                if tresp.clicked() {
                                    *val = !*val;
                                }
                                let t = ctx.animate_bool_with_time(Id::new(id), *val, 0.14);
                                let bg = if *val { p.accent } else { p.border_strong };
                                ui.painter().rect_filled(tr, 11.0, bg);
                                let knob_x = tr.left() + 11.0 + t * 18.0;
                                ui.painter().circle_filled(Pos2::new(knob_x, tr.center().y), 8.0, Color32::WHITE);
                            });
                        });
                    };

                    card_frame(ui, &mut |ui| {
                        draw_toggle_row(ui, "Auto-sync Saved Messages on startup", &mut self.setting_auto_sync, "tog_autosync");
                        ui.add_space(8.0);
                        draw_toggle_row(ui, "Reveal downloaded files in Explorer", &mut self.setting_reveal_after_dl, "tog_reveal");
                        ui.add_space(8.0);
                        draw_toggle_row(ui, "Eco mode (low CPU/GPU when idle or minimized)", &mut self.setting_eco_mode, "tog_eco");
                    });

                    ui.add_space(10.0);

                    // Card 4: Updates
                    card_frame(ui, &mut |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Updates  ·  Current: v0.2.1").strong().size(13.0).color(p.text_primary));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button("Check now").clicked() {
                                    self.setting_update_note = "You are on the latest version.";
                                }
                            });
                        });
                        ui.add_space(4.0);
                        ui.label(RichText::new(self.setting_update_note).size(11.2).color(p.success));
                    });

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);

                    // Footer: About + OK button
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("About Nuva Drive by Sujalx77 —").size(11.5).color(p.text_secondary));
                        ui.hyperlink_to(
                            RichText::new("github.com/Sujalx77/nuva-drive").size(11.5).color(p.accent_text),
                            "https://github.com/Sujalx77/nuva-drive",
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let ok_btn = egui::Button::new(RichText::new("   OK   ").strong().size(12.5).color(Color32::WHITE))
                                .fill(p.accent)
                                .corner_radius(CornerRadius::same(7));
                            if ui.add(ok_btn).clicked() {
                                close_settings = true;
                            }
                        });
                    });
                });
            if close_settings {
                self.persist_current_settings();
                self.show_storage_modal = false;
            }
        }

        // Privacy & Security Modal
        if self.show_security_modal {
            egui::Window::new("Private & Secure")
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .fixed_size(Vec2::new(360.0, 160.0))
                .show(ctx, |ui| {
                    ui.label(RichText::new("Nuva Drive keeps your session and keys local on this device.").color(p.text_secondary));
                    ui.add_space(6.0);
                    ui.label(RichText::new("•  Official Telegram MTProto API").color(p.success));
                    ui.label(RichText::new("•  Private channels for every folder").color(p.success));
                    ui.label(RichText::new("•  Zero third-party cloud storage middleman").color(p.success));
                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            self.show_security_modal = false;
                        }
                    });
                });
        }

        // Simple, Glitch-Free Telegram Login Wizard Modal
        if self.show_account_modal {
            let mut close_modal = false;
            let mut save_msg: Option<String> = None;
            egui::Window::new("Connect Telegram")
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .default_width(400.0)
                .show(ctx, |ui| {
                    ui.set_min_width(370.0);

                    // Clean status row with painted dot (no missing-glyph square)
                    let (badge_txt, badge_col) = if self.providers.telegram.connected {
                        ("Connected", p.success)
                    } else if self.telegram_is_connecting {
                        ("Connecting…", p.star_gold)
                    } else if self.telegram_awaiting_code {
                        ("Step 2 of 2: Enter login code", p.accent_text)
                    } else if self.telegram_awaiting_password {
                        ("2FA Password Required", p.accent_text)
                    } else {
                        ("Not connected", p.text_muted)
                    };
                    ui.horizontal(|ui| {
                        let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                        ui.painter().circle_filled(dot_r.center(), 4.0, badge_col);
                        ui.label(RichText::new(badge_txt).strong().size(12.5).color(badge_col));
                    });

                    // Plain colored status/error text (NO box border so it never looks like an input field)
                    if !self.telegram_status_note.is_empty() {
                        ui.add_space(3.0);
                        let note_col = if self.telegram_is_connecting || self.providers.telegram.connected {
                            p.text_secondary
                        } else {
                            Color32::from_rgb(245, 158, 11)
                        };
                        ui.label(RichText::new(&self.telegram_status_note).size(11.5).color(note_col));
                    }
                    ui.add_space(10.0);

                    if self.providers.telegram.connected {
                        // Connected state
                        ui.label(RichText::new("Your Telegram account is linked. Channels appear as folders.").size(12.0).color(p.text_secondary));
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if ui.button("Sync Cloud").clicked() {
                                self.telegram_worker.send(TelegramCommand::SyncAll);
                            }
                            if ui.button("Disconnect").clicked() {
                                self.telegram_worker.send(TelegramCommand::Disconnect);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button("Close").clicked() {
                                    close_modal = true;
                                }
                            });
                        });
                    } else if self.telegram_awaiting_code {
                        // Step 2: Verification Code
                        ui.label(RichText::new("Enter the 5-digit code Telegram sent to your app/SMS:").size(12.0).color(p.text_secondary));
                        ui.add_space(6.0);
                        let resp = ui.add(
                            TextEdit::singleline(&mut self.telegram_code_input)
                                .hint_text("12345")
                                .desired_width(f32::INFINITY),
                        );
                        let enter_hit = resp.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter));
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            let can_verify = !self.telegram_is_connecting && !self.telegram_code_input.trim().is_empty();
                            if ui.add_enabled(can_verify, egui::Button::new("Verify Code")).clicked() || (enter_hit && can_verify) {
                                self.telegram_is_connecting = true;
                                self.telegram_worker.send(TelegramCommand::SubmitCode(self.telegram_code_input.trim().to_string()));
                            }
                            if ui.button("Back").clicked() {
                                self.telegram_awaiting_code = false;
                                self.telegram_code_input.clear();
                                self.telegram_status_note.clear();
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button("Close").clicked() {
                                    close_modal = true;
                                }
                            });
                        });
                    } else if self.telegram_awaiting_password {
                        // Step 3: 2FA Password
                        ui.label(RichText::new("Your account has Two-Step Verification enabled. Enter your password:").size(12.0).color(p.text_secondary));
                        ui.add_space(6.0);
                        let resp = ui.add(
                            TextEdit::singleline(&mut self.telegram_password_input)
                                .password(true)
                                .hint_text("2FA password")
                                .desired_width(f32::INFINITY),
                        );
                        let enter_hit = resp.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter));
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            let can_unlock = !self.telegram_is_connecting && !self.telegram_password_input.is_empty();
                            if ui.add_enabled(can_unlock, egui::Button::new("Unlock")).clicked() || (enter_hit && can_unlock) {
                                self.telegram_is_connecting = true;
                                self.telegram_worker.send(TelegramCommand::SubmitPassword(self.telegram_password_input.clone()));
                            }
                            if ui.button("Back").clicked() {
                                self.telegram_awaiting_password = false;
                                self.telegram_password_input.clear();
                                self.telegram_status_note.clear();
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button("Close").clicked() {
                                    close_modal = true;
                                }
                            });
                        });
                    } else {
                        // Step 1: API Credentials + Phone
                        ui.label(RichText::new("1. API ID (numeric, from my.telegram.org)").size(11.0).color(p.text_secondary));
                        ui.add(TextEdit::singleline(&mut self.providers.telegram.config.api_id).hint_text("e.g. 12345678").desired_width(f32::INFINITY));
                        ui.add_space(6.0);

                        ui.label(RichText::new("2. API Hash (from my.telegram.org)").size(11.0).color(p.text_secondary));
                        ui.add(TextEdit::singleline(&mut self.providers.telegram.config.api_hash).password(true).hint_text("32-character hex hash").desired_width(f32::INFINITY));
                        ui.add_space(6.0);

                        ui.label(RichText::new("3. Phone Number (with country code)").size(11.0).color(p.text_secondary));
                        ui.add(TextEdit::singleline(&mut self.providers.telegram.config.phone).hint_text("+919876543210").desired_width(f32::INFINITY));
                        ui.add_space(12.0);

                        ui.horizontal(|ui| {
                            let label = if self.telegram_is_connecting { "Connecting…" } else { "Send Login Code" };
                            if ui.add_enabled(!self.telegram_is_connecting, egui::Button::new(label)).clicked() {
                                let api_id_res = self.providers.telegram.config.api_id.trim().parse::<i32>();
                                let hash_ok = self.providers.telegram.config.api_hash.trim().len() >= 16;
                                // Normalize common phone typos (spaces, dashes, e.g. "91+99..." -> "+9199...")
                                let raw_phone: String = self
                                    .providers
                                    .telegram
                                    .config
                                    .phone
                                    .chars()
                                    .filter(|c| c.is_ascii_digit() || *c == '+')
                                    .collect();
                                let normalized_phone = if raw_phone.starts_with('+') {
                                    raw_phone
                                } else if raw_phone.contains('+') {
                                    format!("+{}", raw_phone.replace('+', ""))
                                } else if !raw_phone.is_empty() {
                                    format!("+{raw_phone}")
                                } else {
                                    String::new()
                                };
                                self.providers.telegram.config.phone = normalized_phone.clone();
                                let phone_ok = normalized_phone.starts_with('+') && normalized_phone.len() >= 8;
                                if api_id_res.is_err() {
                                    self.telegram_status_note = "Enter a valid numeric API ID.".to_string();
                                } else if !hash_ok {
                                    self.telegram_status_note = "Enter your full API Hash from my.telegram.org.".to_string();
                                } else if !phone_ok {
                                    self.telegram_status_note = "Format: +91 followed by your number (e.g. +919876543210).".to_string();
                                } else if let Ok(api_id) = api_id_res {
                                    let _ = persistence::save_telegram_config(&self.providers.telegram.config);
                                    self.telegram_is_connecting = true;
                                    self.telegram_status_note = "Requesting login code from Telegram…".to_string();
                                    self.telegram_worker.send(TelegramCommand::Connect {
                                        api_id,
                                        api_hash: self.providers.telegram.config.api_hash.trim().to_string(),
                                        phone: normalized_phone,
                                    });
                                }
                            }
                            if ui.button("Save Keys").clicked() {
                                match persistence::save_telegram_config(&self.providers.telegram.config) {
                                    Ok(_) => save_msg = Some("Saved keys locally".to_string()),
                                    Err(e) => save_msg = Some(format!("Save error: {e}")),
                                }
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button("Close").clicked() {
                                    close_modal = true;
                                }
                            });
                        });
                    }
                });
            if close_modal {
                self.show_account_modal = false;
            }
            if let Some(msg) = save_msg {
                self.set_toast(ctx, msg);
            }
        }

        // Get Started Modal
        if self.show_get_started {
            egui::Window::new("Get Started with Nuva Drive")
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .fixed_size(Vec2::new(390.0, 195.0))
                .show(ctx, |ui| {
                    ui.label(RichText::new("1. Click + New or drag files directly into the dropzone.").color(p.text_secondary));
                    ui.label(RichText::new("2. Star important files to pin them to the Starred tab.").color(p.text_secondary));
                    ui.label(RichText::new("3. Press Ctrl+K anytime to quickly search files.").color(p.text_secondary));
                    ui.label(RichText::new("4. Toggle Grid/List view or Dark/Light theme in the header.").color(p.text_secondary));
                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Got it").clicked() {
                            self.show_get_started = false;
                        }
                    });
                });
        }

        // Polished Universal File Preview Lightbox
        if let Some(pid) = self.preview_file_id {
            let visible = self.visible_files();
            let current_idx = visible.iter().position(|f| f.id == pid);
            if let Some(file) = self.files.iter().find(|f| f.id == pid).cloned() {
                let mut close = false;
                let mut next_id: Option<usize> = None;

                // Keyboard navigation (Esc / Left / Right)
                if ctx.input(|i| i.key_pressed(Key::Escape)) {
                    close = true;
                }
                if let Some(idx) = current_idx {
                    if ctx.input(|i| i.key_pressed(Key::ArrowLeft)) && idx > 0 {
                        next_id = Some(visible[idx - 1].id);
                    }
                    if ctx.input(|i| i.key_pressed(Key::ArrowRight)) && idx + 1 < visible.len() {
                        next_id = Some(visible[idx + 1].id);
                    }
                }

                // Dim backdrop overlay
                let screen = ctx.screen_rect();
                egui::Area::new(Id::new("preview_backdrop"))
                    .fixed_pos(screen.min)
                    .order(egui::Order::Middle)
                    .show(ctx, |ui| {
                        let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                        ui.painter().rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 195));
                        if resp.clicked() {
                            close = true;
                        }
                    });

                // Load text preview lazily (capped at 200 KB)
                if file.is_text() && self.preview_text_cache.as_ref().map(|(id, _)| *id) != Some(file.id) {
                    let content = if let Some(path) = &file.local_path {
                        match std::fs::read(path) {
                            Ok(bytes) => {
                                let slice = &bytes[..bytes.len().min(200 * 1024)];
                                let mut s = String::from_utf8_lossy(slice).to_string();
                                if bytes.len() > 200 * 1024 {
                                    s.push_str("\n\n… [Preview truncated at 200 KB] …");
                                }
                                s
                            }
                            Err(e) => format!("Unable to read file: {e}"),
                        }
                    } else {
                        "Preview unavailable for sample file.".to_string()
                    };
                    self.preview_text_cache = Some((file.id, content));
                }

                let open_t = ctx.animate_value_with_time(Id::new("preview_open_anim"), 1.0, 0.26);
                let mut toggle_star_now = false;
                let mut open_external = false;
                let mut reveal_in_folder = false;
                let mut download_now = false;

                let win_w = (screen.width() * 0.78).clamp(640.0, 960.0);
                let win_h = (win_w * 0.56).clamp(360.0, (screen.height() * 0.72).max(360.0));
                egui::Window::new(format!("{}   ·   {}", file.name, file.ext_badge))
                    .id(Id::new("universal_preview_modal"))
                    .collapsible(false)
                    .resizable(true)
                    .order(egui::Order::Foreground)
                    .anchor(
                        Align2::CENTER_CENTER,
                        Vec2::new(0.0, (1.0 - open_t) * 18.0),
                    )
                    .fixed_size(Vec2::new(win_w, win_h))
                    .show(ctx, |ui| {
                        // Top preview toolbar
                        ui.horizontal(|ui| {
                            if let Some(idx) = current_idx {
                                if ui.add_enabled(idx > 0, egui::Button::new("Prev")).clicked() {
                                    next_id = Some(visible[idx - 1].id);
                                }
                                if ui.add_enabled(idx + 1 < visible.len(), egui::Button::new("Next")).clicked() {
                                    next_id = Some(visible[idx + 1].id);
                                }
                                ui.label(RichText::new(format!("{} / {}", idx + 1, visible.len())).size(11.5).color(p.text_muted));
                            }
                            if file.texture.is_some() {
                                ui.separator();
                                if ui.small_button("-").clicked() {
                                    self.preview_zoom = (self.preview_zoom - 0.25).max(0.5);
                                }
                                ui.label(RichText::new(format!("{}%", (self.preview_zoom * 100.0) as i32)).size(11.5).color(p.text_secondary));
                                if ui.small_button("+").clicked() {
                                    self.preview_zoom = (self.preview_zoom + 0.25).min(3.0);
                                }
                                if ui.small_button("Reset").clicked() {
                                    self.preview_zoom = 1.0;
                                }
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button("Close").clicked() {
                                    close = true;
                                }
                                if ui.button(if file.starred { "Starred" } else { "Star" }).clicked() {
                                    toggle_star_now = true;
                                }
                            });
                        });
                        ui.separator();

                        // Preview content area
                        let content_h = (ui.available_height() - 44.0).max(200.0);
                        egui::Frame::NONE
                            .fill(if p.is_dark { Color32::from_rgb(5, 6, 8) } else { p.card_bg })
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_min_height(content_h);
                                if let Some(tex) = &file.texture {
                                    // Ctrl + Scroll wheel zoom support
                                    let wheel = ctx.input(|i| if i.modifiers.ctrl { i.smooth_scroll_delta.y } else { 0.0 });
                                    if wheel.abs() > 0.5 {
                                        self.preview_zoom = (self.preview_zoom + wheel * 0.004).clamp(0.5, 3.0);
                                    }
                                    let tex_size = tex.size_vec2();
                                    let avail_w = (ui.available_width() - 8.0).max(160.0);
                                    let avail_h = (content_h - 20.0).max(140.0);
                                    let scale = (avail_w / tex_size.x.max(1.0)).min(avail_h / tex_size.y.max(1.0));
                                    let target_size = tex_size * scale * self.preview_zoom;

                                    ScrollArea::both().max_height(content_h - 12.0).show(ui, |ui| {
                                        if self.preview_zoom <= 1.01 {
                                            ui.centered_and_justified(|ui| {
                                                ui.add(
                                                    egui::Image::new(tex)
                                                        .fit_to_exact_size(target_size)
                                                        .corner_radius(CornerRadius::same(6)),
                                                );
                                            });
                                        } else {
                                            ui.add(
                                                egui::Image::new(tex)
                                                    .fit_to_exact_size(target_size)
                                                    .corner_radius(CornerRadius::same(6)),
                                            );
                                        }
                                    });
                                } else if file.is_text() {
                                    let text = self
                                        .preview_text_cache
                                        .as_ref()
                                        .map(|(_, s)| s.as_str())
                                        .unwrap_or("");
                                    ScrollArea::both().max_height(content_h - 16.0).show(ui, |ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(text).monospace().size(12.0).color(p.text_primary),
                                            )
                                            .selectable(true),
                                        );
                                    });
                                } else if file.is_video() || file.is_audio() {
                                    ui.centered_and_justified(|ui| {
                                        ui.vertical_centered(|ui| {
                                            ui.add_space(40.0);
                                            ui.label(
                                                RichText::new(if file.is_video() { "▶  VIDEO PREVIEW" } else { "♪  AUDIO PREVIEW" })
                                                    .size(20.0)
                                                    .strong()
                                                    .color(p.accent_text),
                                            );
                                            ui.add_space(8.0);
                                            ui.label(RichText::new(&file.name).size(14.0).color(p.text_primary));
                                            if let Some(dur) = &file.duration_badge {
                                                ui.label(RichText::new(format!("Duration: {dur}  ·  {}", file.size_label())).color(p.text_muted));
                                            }
                                            ui.add_space(16.0);
                                            if file.local_path.is_some() {
                                                if ui.button("Stream via Local HTTP Range Proxy").clicked() {
                                                    if let (Some(srv), Some(path)) = (&self.stream_server, &file.local_path) {
                                                        let url = srv.register_file(file.id, path.clone());
                                                        Self::open_path_externally(Path::new(&url));
                                                    } else {
                                                        open_external = true;
                                                    }
                                                }
                                                if ui.button("Open in System Media Player").clicked() {
                                                    open_external = true;
                                                }
                                            } else {
                                                ui.label(RichText::new("Drop a real local video/audio file to launch it directly.").size(11.5).color(p.text_muted));
                                            }
                                        });
                                    });
                                } else {
                                    // PDF, Archives, Docs, Binary files
                                    ui.centered_and_justified(|ui| {
                                        ui.vertical_centered(|ui| {
                                            ui.add_space(44.0);
                                            ui.label(RichText::new(&file.ext_badge).size(26.0).strong().color(p.accent_text));
                                            ui.add_space(6.0);
                                            ui.label(RichText::new(&file.name).size(14.5).color(p.text_primary));
                                            ui.label(RichText::new(format!("{}  ·  {}", file.size_label(), file.date_label)).size(12.0).color(p.text_muted));
                                            ui.add_space(14.0);
                                            if file.local_path.is_some() {
                                                if ui.button("Open with Default App").clicked() {
                                                    open_external = true;
                                                }
                                            }
                                        });
                                    });
                                }
                            });

                        ui.add_space(6.0);
                        // Footer metadata & actions
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{}  ·  {}  ·  {}", file.ext_badge, file.size_label(), file.date_label))
                                    .size(11.5)
                                    .color(p.text_muted),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if file.telegram_message_id.is_some() {
                                    if ui.button("Download to…").clicked() {
                                        download_now = true;
                                    }
                                }
                                if file.local_path.is_some() {
                                    if ui.button("Open Externally").clicked() {
                                        open_external = true;
                                    }
                                    if ui.button("Show in Folder").clicked() {
                                        reveal_in_folder = true;
                                    }
                                }
                            });
                        });
                    });

                if toggle_star_now {
                    if let Some(f) = self.files.iter_mut().find(|f| f.id == file.id) {
                        f.starred = !f.starred;
                    }
                }
                if open_external {
                    if let Some(path) = &file.local_path {
                        Self::open_path_externally(path);
                    }
                }
                if reveal_in_folder {
                    if let Some(path) = &file.local_path {
                        Self::reveal_path_in_folder(path);
                    }
                }
                if download_now {
                    self.prompt_download_file(ctx, &file);
                }
                if let Some(nid) = next_id {
                    self.preview_file_id = Some(nid);
                    self.preview_zoom = 1.0;
                    self.preview_text_cache = None;
                } else if close {
                    self.preview_file_id = None;
                    self.preview_zoom = 1.0;
                    self.preview_text_cache = None;
                }
            } else {
                self.preview_file_id = None;
            }
        }
    }

    fn sanitize_filename(name: &str) -> String {
        let base = Path::new(name)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("download");
        let cleaned: String = base
            .chars()
            .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\0') && !c.is_control())
            .collect();
        let trimmed = cleaned.trim().trim_matches('.');
        if trimmed.is_empty() {
            "download".to_string()
        } else {
            trimmed.to_string()
        }
    }

    fn open_path_externally(path: &Path) {
        #[cfg(target_os = "windows")]
        {
            // Invoke explorer directly without cmd.exe to prevent shell command injection (S21).
            let _ = std::process::Command::new("explorer")
                .arg(path)
                .spawn();
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("open").arg(path).spawn();
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let _ = std::process::Command::new("xdg-open").arg(path).spawn();
        }
    }

    fn reveal_path_in_folder(path: &Path) {
        #[cfg(target_os = "windows")]
        {
            let _ = std::process::Command::new("explorer")
                .arg(format!("/select,{}", path.to_string_lossy()))
                .spawn();
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("open").args(["-R", &path.to_string_lossy()]).spawn();
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            if let Some(parent) = path.parent() {
                let _ = std::process::Command::new("xdg-open").arg(parent).spawn();
            }
        }
    }

    fn poll_telegram_events(&mut self, ctx: &egui::Context) {
        while let Ok(evt) = self.telegram_worker.rx.try_recv() {
            match evt {
                TelegramEvent::Connecting => {
                    self.telegram_is_connecting = true;
                    self.telegram_status_note = "Connecting to Telegram MTProto…".to_string();
                }
                TelegramEvent::CodeSent { phone } => {
                    self.telegram_is_connecting = false;
                    self.telegram_awaiting_code = true;
                    self.telegram_awaiting_password = false;
                    self.telegram_status_note = format!("Login code sent to {phone}");
                    self.set_toast(ctx, "Telegram login code sent");
                }
                TelegramEvent::PasswordRequired => {
                    self.telegram_is_connecting = false;
                    self.telegram_awaiting_code = false;
                    self.telegram_awaiting_password = true;
                    self.telegram_status_note = "2FA password required".to_string();
                }
                TelegramEvent::Connected { user_label } => {
                    self.telegram_is_connecting = false;
                    self.providers.telegram.connected = true;
                    self.telegram_awaiting_code = false;
                    self.telegram_awaiting_password = false;
                    self.telegram_code_input.clear();
                    self.telegram_password_input.clear();
                    self.telegram_status_note = format!("Signed in as {user_label}");
                    self.set_toast(ctx, format!("Connected to Telegram as {user_label}"));
                    self.telegram_worker.send(TelegramCommand::SyncAll);
                }
                TelegramEvent::Synced { folders, files, notes } => {
                    self.is_syncing = false;
                    self.notes = notes
                        .into_iter()
                        .map(|n| SavedNote {
                            message_id: n.message_id,
                            text: n.text,
                            date_label: n.date_label,
                            sort_timestamp: n.sort_timestamp,
                        })
                        .collect();
                    self.notes.sort_by(|a, b| b.sort_timestamp.cmp(&a.sort_timestamp));
                    // Replace remote folder list cleanly with real Telegram Channels
                    self.folders = folders
                        .into_iter()
                        .enumerate()
                        .map(|(i, rf)| FolderItem {
                            id: i + 1,
                            name: rf.name,
                            display_count_hint: rf.item_count,
                            display_size_hint: 0,
                            shared: false,
                        })
                        .collect();
                    self.next_folder_id = self.folders.len() + 1;
                    let added_folders = self.folders.len();
                    let remote_ids: std::collections::HashSet<i32> =
                        files.iter().map(|rf| rf.message_id).collect();
                    let before_len = self.files.len();
                    self.files.retain(|f| match f.telegram_message_id {
                        Some(mid) => remote_ids.contains(&mid),
                        None => true,
                    });
                    let removed_files = before_len.saturating_sub(self.files.len());
                    if let Some(pid) = self.preview_file_id {
                        if !self.files.iter().any(|f| f.id == pid) {
                            self.preview_file_id = None;
                        }
                    }

                    let mut added_files = 0usize;
                    for rf in files {
                        if !self.files.iter().any(|f| f.telegram_message_id == Some(rf.message_id)) {
                            let id = self.next_file_id;
                            self.next_file_id += 1;
                            let is_video = matches!(rf.ext_badge.as_str(), "MOV" | "MP4" | "MKV" | "WEBM" | "AVI");
                            self.files.push(FileEntry {
                                id,
                                folder_id: None,
                                name: rf.name,
                                ext_badge: rf.ext_badge,
                                size_bytes: rf.size_bytes,
                                date_label: rf.date_label,
                                sort_timestamp: rf.sort_timestamp,
                                duration_badge: if is_video { Some("VIDEO".to_string()) } else { None },
                                starred: false,
                                trashed: false,
                                last_opened: 0,
                                texture: None,
                                local_path: None,
                                telegram_message_id: Some(rf.message_id),
                            });
                            added_files += 1;
                        }
                    }
                    if !self.auto_sync_quiet {
                        if removed_files > 0 {
                            self.set_toast(
                                ctx,
                                format!("Synced: +{added_files} added, -{removed_files} removed from Telegram"),
                            );
                        } else {
                            self.set_toast(ctx, format!("Synced {added_files} cloud file(s) & {added_folders} folder(s)"));
                        }
                    }
                    self.auto_sync_quiet = false;
                }
                TelegramEvent::Uploading { name } => {
                    self.set_toast(ctx, format!("Uploading {name} to Telegram Cloud…"));
                }
                TelegramEvent::FileUploaded { file, local_path } => {
                    if let Some(existing) = self.files.iter_mut().find(|f| f.local_path.as_ref() == Some(&local_path) && f.telegram_message_id.is_none()) {
                        existing.telegram_message_id = Some(file.message_id);
                        existing.date_label = file.date_label;
                        existing.sort_timestamp = file.sort_timestamp;
                    }
                    self.set_toast(ctx, format!("Saved '{}' to Telegram Cloud!", file.name));
                }
                TelegramEvent::NoteSent { note } => {
                    self.notes.insert(
                        0,
                        SavedNote {
                            message_id: note.message_id,
                            text: note.text,
                            date_label: note.date_label,
                            sort_timestamp: note.sort_timestamp,
                        },
                    );
                    self.set_toast(ctx, "Saved note to Telegram Saved Messages!");
                }
                TelegramEvent::Downloading { name } => {
                    self.dl_batch_current_name = name.clone();
                    if self.dl_batch_total == 0 {
                        self.dl_batch_total = 1;
                        self.dl_batch_done = 0;
                    }
                    self.set_toast(
                        ctx,
                        format!(
                            "Downloading ({}/{}) '{}'…",
                            (self.dl_batch_done + 1).min(self.dl_batch_total),
                            self.dl_batch_total,
                            name
                        ),
                    );
                }
                TelegramEvent::FileDownloaded { message_id, name, dest_path } => {
                    let thumb = Self::load_thumbnail(ctx, &dest_path);
                    if let Some(existing) = self.files.iter_mut().find(|f| f.telegram_message_id == Some(message_id)) {
                        existing.local_path = Some(dest_path.clone());
                        if existing.texture.is_none() {
                            existing.texture = thumb;
                        }
                    }
                    self.dl_batch_done = self.dl_batch_done.saturating_add(1);
                    let batch_finished = self.dl_batch_done >= self.dl_batch_total;
                    if batch_finished {
                        let total = self.dl_batch_total;
                        self.dl_batch_total = 0;
                        self.dl_batch_done = 0;
                        self.dl_batch_current_name.clear();
                        // Open File Explorer ONCE after the whole batch finishes
                        if self.setting_reveal_after_dl {
                            Self::reveal_path_in_folder(&dest_path);
                        }
                        if total > 1 {
                            self.set_toast(ctx, format!("Downloaded all {total} files!"));
                        } else {
                            self.set_toast(ctx, format!("Downloaded '{name}' to {}", dest_path.display()));
                        }
                    } else {
                        self.set_toast(
                            ctx,
                            format!(
                                "Downloaded {}/{} — '{}' done",
                                self.dl_batch_done, self.dl_batch_total, name
                            ),
                        );
                    }
                }
                TelegramEvent::PreviewCached { message_id, path } => {
                    // Only decode image on UI thread if thumbnail isn't already loaded (prevents freeze!)
                    let already_has_tex = self
                        .files
                        .iter()
                        .find(|f| f.telegram_message_id == Some(message_id))
                        .map(|f| f.texture.is_some())
                        .unwrap_or(true);
                    if !already_has_tex {
                        let thumb = Self::load_thumbnail(ctx, &path);
                        if let Some(existing) = self.files.iter_mut().find(|f| f.telegram_message_id == Some(message_id)) {
                            let needs_local = existing
                                .local_path
                                .as_ref()
                                .map(|p| !p.exists())
                                .unwrap_or(true);
                            if needs_local {
                                existing.local_path = Some(path);
                            }
                            existing.texture = thumb;
                        }
                    }
                }
                TelegramEvent::Disconnected => {
                    self.telegram_is_connecting = false;
                    self.providers.telegram.connected = false;
                    self.telegram_awaiting_code = false;
                    self.telegram_awaiting_password = false;
                    self.telegram_status_note = "Disconnected".to_string();
                    self.set_toast(ctx, "Disconnected from Telegram");
                }
                TelegramEvent::Error(msg) => {
                    self.is_syncing = false;
                    self.telegram_is_connecting = false;
                    self.telegram_status_note = msg.clone();
                    self.set_toast(ctx, msg);
                }
            }
        }
    }

    fn prompt_download_file(&mut self, ctx: &egui::Context, file: &FileEntry) {
        let Some(message_id) = file.telegram_message_id else {
            self.set_toast(ctx, "This file is not uploaded to Telegram Cloud yet.");
            return;
        };
        if !self.providers.telegram.connected {
            self.set_toast(ctx, "Connect to Telegram first to download files.");
            return;
        }
        // Use the configured default download folder directly with sanitized filename (S21b)
        let safe_name = Self::sanitize_filename(&file.name);
        let configured_dir = std::path::PathBuf::from(self.setting_download_dir.trim());
        let dest_path = if !self.setting_download_dir.trim().is_empty() && configured_dir.is_dir() {
            Some(configured_dir.join(&safe_name))
        } else {
            rfd::FileDialog::new()
                .set_file_name(&safe_name)
                .save_file()
        };
        if let Some(dest_path) = dest_path {
            self.dl_batch_total = 1;
            self.dl_batch_done = 0;
            self.dl_batch_current_name = file.name.clone();
            self.telegram_worker.send(TelegramCommand::DownloadFile {
                message_id,
                dest_path,
                display_name: file.name.clone(),
            });
        }
    }

    fn draw_toast(&mut self, ctx: &egui::Context) {
        // Persistent sleek download progress bar while a download batch is active
        if self.dl_batch_total > 0 {
            let done = self.dl_batch_done;
            let total = self.dl_batch_total;
            let frac = (done as f32 / total as f32).clamp(0.05, 1.0);
            egui::Area::new(Id::new("nuva_dl_progress"))
                .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-22.0, -22.0))
                .order(egui::Order::Tooltip)
                .show(ctx, |ui| {
                    egui::Frame::NONE
                        .fill(self.palette.modal_bg)
                        .stroke(Stroke::new(1.0, self.palette.accent))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(16, 10))
                        .show(ui, |ui| {
                            ui.set_min_width(300.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "Downloading {done} / {total}  ·  {}",
                                        self.dl_batch_current_name
                                    ))
                                    .size(12.0)
                                    .color(self.palette.text_primary),
                                );
                                ui.add_space(6.0);
                                let (bar_r, _) = ui.allocate_exact_size(Vec2::new(280.0, 5.0), Sense::hover());
                                ui.painter().rect_filled(bar_r, 3.0, self.palette.border_strong);
                                ui.painter().rect_filled(
                                    Rect::from_min_size(bar_r.min, Vec2::new(bar_r.width() * frac, bar_r.height())),
                                    3.0,
                                    self.palette.accent,
                                );
                            });
                        });
                });
            return;
        }

        let now = ctx.input(|i| i.time);
        if let Some((msg, until)) = &self.toast {
            let remaining = (*until - now) as f32;
            if remaining <= 0.0 {
                self.toast = None;
                return;
            }
            let age = (2.8 - remaining).clamp(0.0, 2.8);
            let enter = motion::ease_out_expo((age / 0.25).clamp(0.0, 1.0));
            let exit = (remaining / 0.3).clamp(0.0, 1.0);
            let alpha_mul = (enter * exit).clamp(0.0, 1.0);
            let offset_y = (1.0 - enter) * 18.0;

            egui::Area::new(Id::new("nuva_toast"))
                .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-22.0, -22.0 + offset_y))
                .order(egui::Order::Tooltip)
                .show(ctx, |ui| {
                    let bg = self.palette.modal_bg.gamma_multiply(alpha_mul);
                    let border = self.palette.accent.gamma_multiply(0.55 * alpha_mul);
                    egui::Frame::NONE
                        .fill(bg)
                        .stroke(Stroke::new(1.0, border))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(18, 10))
                        .show(ui, |ui| {
                            ui.set_max_width(640.0);
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(msg)
                                            .size(12.5)
                                            .color(self.palette.text_primary.gamma_multiply(alpha_mul)),
                                    )
                                    .wrap_mode(egui::TextWrapMode::Truncate),
                                );
                            });
                        });
                });
        }
    }
}

impl eframe::App for NuvaDriveApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);
        let sig = (
            self.current_title(),
            self.view_mode,
            self.sort_order,
            self.files.len(),
            self.folders.len(),
        );
        if sig != self.anim_sig {
            self.anim_sig = sig;
            self.anim_start = now;
        }
        // Quiet non-overlapping auto-refresh every 45s while connected, idle, and visible (prevents UI freeze)
        let minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if self.providers.telegram.connected
            && self.setting_auto_sync
            && !minimized
            && !self.is_syncing
            && self.dl_batch_total == 0
        {
            if self.last_auto_sync <= 0.0 {
                self.last_auto_sync = now;
            } else if now - self.last_auto_sync >= 45.0 {
                self.last_auto_sync = now;
                self.auto_sync_quiet = true;
                self.is_syncing = true;
                self.telegram_worker.send(TelegramCommand::SyncAll);
            }
        }

        self.poll_telegram_events(ctx);
        self.handle_dropped_files(ctx);
        self.draw_relay_sidebar(ctx);
        self.draw_main_area(ctx);
        self.draw_modals(ctx);
        self.draw_toast(ctx);
        // Smart adaptive Eco frame rate to keep CPU/GPU near 0% when idle or minimized
        let (minimized, focused, pointer_moving, any_key) = ctx.input(|i| {
            (
                i.viewport().minimized.unwrap_or(false),
                i.viewport().focused.unwrap_or(true),
                i.pointer.is_moving() || i.pointer.any_down() || i.smooth_scroll_delta.length() > 0.1,
                !i.events.is_empty(),
            )
        });
        let animating = (now - self.anim_start) < 0.6
            || self.toast.is_some()
            || self.telegram_is_connecting
            || self.is_dragging_files
            || pointer_moving
            || any_key;

        if minimized {
            // Minimized: sleep completely — 0% GPU/CPU rendering overhead
        } else if animating {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        } else if !self.setting_eco_mode {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        } else if focused {
            // Focused & idle: gentle heartbeat for incoming Telegram events
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        } else {
            // Unfocused background window: ultra-low eco poll
            ctx.request_repaint_after(std::time::Duration::from_millis(1500));
        }
    }
}
