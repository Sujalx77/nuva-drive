use crate::icons;
use crate::model::{format_bytes, FileEntry, FolderItem, NavView, SortOrder, ViewMode};
use crate::motion;
use crate::theme::{apply_theme, Palette};
use crate::thumbnails::{make_sample_texture, SampleArt};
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
    active_nav: NavView,
    folders_expanded: bool,
    next_folder_id: usize,
    next_file_id: usize,
    open_counter: u64,

    // View & filters
    search_query: String,
    focus_search: bool,
    sort_order: SortOrder,
    view_mode: ViewMode,
    selected_ids: HashSet<usize>,
    show_info_panel: bool,

    // Popups & Modals
    show_new_menu: bool,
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

    // Storage metrics
    storage_quota_bytes: u64,
    base_used_bytes: u64,

    // Status toast & drag state
    toast: Option<(String, f64)>,
    is_dragging_files: bool,
}

impl NuvaDriveApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let palette = Palette::oled_black();
        apply_theme(&cc.egui_ctx, palette);

        let folders = vec![
            FolderItem {
                id: 1,
                name: "wertyjk".to_string(),
                display_count_hint: 18,
                display_size_hint: 2_576_980_377, // 2.4 GB
                shared: true,
            },
            FolderItem {
                id: 2,
                name: "nnnnn".to_string(),
                display_count_hint: 6,
                display_size_hint: 450_887_680, // 430 MB
                shared: false,
            },
        ];

        let files = vec![
            FileEntry {
                id: 1,
                folder_id: None,
                name: "IMG_7911.png".to_string(),
                ext_badge: "PNG".to_string(),
                size_bytes: 912_261, // ~0.9 MB
                date_label: "13 Sept 2026".to_string(),
                sort_timestamp: 500,
                duration_badge: None,
                starred: false,
                trashed: false,
                last_opened: 4,
                texture: Some(make_sample_texture(&cc.egui_ctx, "art_night", SampleArt::NightStreet)),
                local_path: None,
            },
            FileEntry {
                id: 2,
                folder_id: None,
                name: "IMG_7335 - DAY-02.mov".to_string(),
                ext_badge: "MOV".to_string(),
                size_bytes: 44_354_764, // 42.3 MB
                date_label: "13 Sept 2026".to_string(),
                sort_timestamp: 400,
                duration_badge: Some("01:29".to_string()),
                starred: false,
                trashed: false,
                last_opened: 5,
                texture: Some(make_sample_texture(&cc.egui_ctx, "art_fog", SampleArt::FoggyVideo)),
                local_path: None,
            },
            FileEntry {
                id: 3,
                folder_id: None,
                name: "wall1.png".to_string(),
                ext_badge: "PNG".to_string(),
                size_bytes: 1_572_864, // 1.5 MB
                date_label: "13 Sept 2026".to_string(),
                sort_timestamp: 300,
                duration_badge: None,
                starred: false,
                trashed: false,
                last_opened: 3,
                texture: Some(make_sample_texture(&cc.egui_ctx, "art_glass", SampleArt::AbstractGlass)),
                local_path: None,
            },
            FileEntry {
                id: 4,
                folder_id: None,
                name: "IMG_7889.jpeg".to_string(),
                ext_badge: "JPEG".to_string(),
                size_bytes: 1_677_721, // 1.6 MB
                date_label: "13 Sept 2026".to_string(),
                sort_timestamp: 200,
                duration_badge: None,
                starred: true,
                trashed: false,
                last_opened: 2,
                texture: Some(make_sample_texture(&cc.egui_ctx, "art_sunset", SampleArt::SunsetCity)),
                local_path: None,
            },
            FileEntry {
                id: 5,
                folder_id: None,
                name: "Photo_2026-09-12.png".to_string(),
                ext_badge: "PNG".to_string(),
                size_bytes: 167_014, // 163.1 KB
                date_label: "12 Sept 2026".to_string(),
                sort_timestamp: 100,
                duration_badge: None,
                starred: false,
                trashed: false,
                last_opened: 1,
                texture: Some(make_sample_texture(&cc.egui_ctx, "art_lake", SampleArt::MountainLake)),
                local_path: None,
            },
        ];

        Self {
            palette,
            is_oled: true,
            next_folder_id: 3,
            next_file_id: 6,
            open_counter: 10,
            folders,
            files,
            active_nav: NavView::MyStorage,
            folders_expanded: true,
            search_query: String::new(),
            focus_search: false,
            sort_order: SortOrder::DateDesc,
            view_mode: ViewMode::Grid,
            selected_ids: HashSet::new(),
            show_info_panel: false,
            show_new_menu: false,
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
            storage_quota_bytes: 0, // Unlimited Telegram Cloud storage
            base_used_bytes: 116_600_000, // Brings initial total to ~157.4 MB
            toast: None,
            is_dragging_files: false,
        }
    }

    fn total_used_bytes(&self) -> u64 {
        let live: u64 = self.files.iter().filter(|f| !f.trashed).map(|f| f.size_bytes).sum();
        self.base_used_bytes + live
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
            NavView::Trash => "Trash".to_string(),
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
        let thumb = dyn_img.thumbnail(480, 300).to_rgba8();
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

        self.files.push(FileEntry {
            id,
            folder_id,
            name,
            ext_badge,
            size_bytes,
            date_label: "Just now".to_string(),
            sort_timestamp: 1000 + self.open_counter,
            duration_badge: if is_video { Some("VIDEO".to_string()) } else { None },
            starred: false,
            trashed: false,
            last_opened: self.open_counter,
            texture,
            local_path: Some(path),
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

    fn pick_upload_folder(&mut self, ctx: &egui::Context) {
        if let Some(folder_path) = rfd::FileDialog::new().pick_folder() {
            let name = folder_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("New Folder")
                .to_string();
            let folder_id = self.next_folder_id;
            self.next_folder_id += 1;
            let mut count = 0usize;
            if let Ok(entries) = std::fs::read_dir(&folder_path) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_file() {
                        self.add_local_file(ctx, Some(folder_id), p);
                        count += 1;
                    }
                }
            }
            let total_size: u64 = self
                .files
                .iter()
                .filter(|f| f.folder_id == Some(folder_id))
                .map(|f| f.size_bytes)
                .sum();
            self.folders.push(FolderItem {
                id: folder_id,
                name: name.clone(),
                display_count_hint: count,
                display_size_hint: total_size,
                shared: false,
            });
            self.active_nav = NavView::Folder(folder_id);
            self.set_toast(ctx, format!("Imported '{name}' ({count} files)"));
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
                NavView::Folder(id) => !f.trashed && f.folder_id == Some(id),
            })
            .filter(|f| q.is_empty() || f.name.to_lowercase().contains(&q))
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

    fn draw_sidebar(&mut self, ctx: &egui::Context) {
        let p = self.palette;
        let width = Palette::SIDEBAR_WIDTH;

        egui::SidePanel::left("nuva_sidebar")
            .exact_width(width)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(p.sidebar_bg))
            .show(ctx, |ui| {
                let panel_rect = ui.max_rect();
                ui.painter().line_segment(
                    [panel_rect.right_top(), panel_rect.right_bottom()],
                    Stroke::new(1.0, p.border_subtle),
                );

                // Brand header row: [plane icon] Nuva Drive [Cloud]
                let (brand_rect, _) =
                    ui.allocate_exact_size(Vec2::new(width, 58.0), Sense::hover());
                let logo_rect = Rect::from_min_size(
                    Pos2::new(brand_rect.left() + 14.0, brand_rect.center().y - 14.0),
                    Vec2::splat(28.0),
                );
                icons::draw_nuva_logo(ui.painter(), logo_rect);
                ui.painter().text(
                    Pos2::new(logo_rect.right() + 9.0, brand_rect.center().y),
                    Align2::LEFT_CENTER,
                    "Nuva Drive",
                    FontId::proportional(15.5),
                    p.text_primary,
                );
                let pill_rect = Rect::from_min_size(
                    Pos2::new(logo_rect.right() + 92.0, brand_rect.center().y - 9.0),
                    Vec2::new(40.0, 18.0),
                );
                ui.painter().rect_filled(pill_rect, 5.0, p.card_bg);
                ui.painter().rect_stroke(
                    pill_rect,
                    5.0,
                    Stroke::new(1.0, p.border_card),
                    egui::StrokeKind::Inside,
                );
                ui.painter().text(
                    pill_rect.center(),
                    Align2::CENTER_CENTER,
                    "Cloud",
                    FontId::proportional(10.0),
                    p.text_secondary,
                );

                // + New primary button
                let (new_area, _) = ui.allocate_exact_size(Vec2::new(width, 46.0), Sense::hover());
                let new_btn_rect = Rect::from_min_size(
                    Pos2::new(new_area.left() + 12.0, new_area.top() + 2.0),
                    Vec2::new(width - 24.0, 36.0),
                );
                let new_resp = ui.interact(new_btn_rect, Id::new("btn_new"), Sense::click());
                let new_hover = motion::smooth_hover(ctx, Id::new("btn_new_anim"), new_resp.hovered(), 0.14);
                let new_color = Color32::from_rgb(
                    (p.accent.r() as f32 + (p.accent_hover.r() as f32 - p.accent.r() as f32) * new_hover) as u8,
                    (p.accent.g() as f32 + (p.accent_hover.g() as f32 - p.accent.g() as f32) * new_hover) as u8,
                    (p.accent.b() as f32 + (p.accent_hover.b() as f32 - p.accent.b() as f32) * new_hover) as u8,
                );
                ui.painter().rect_filled(new_btn_rect, 8.0, new_color);
                let now_time = ctx.input(|i| i.time);
                motion::draw_shimmer_sweep(ui.painter(), new_btn_rect, now_time, 4.2, 58);
                ui.painter().text(
                    new_btn_rect.center(),
                    Align2::CENTER_CENTER,
                    "+  New",
                    FontId::proportional(13.5),
                    Color32::WHITE,
                );
                if new_resp.clicked() {
                    self.show_new_menu = !self.show_new_menu;
                }

                // + New dropdown popup
                if self.show_new_menu {
                    egui::Area::new(Id::new("new_menu_popup"))
                        .fixed_pos(Pos2::new(new_btn_rect.left(), new_btn_rect.bottom() + 6.0))
                        .order(egui::Order::Foreground)
                        .show(ctx, |ui| {
                            egui::Frame::NONE
                                .fill(p.modal_bg)
                                .stroke(Stroke::new(1.0, p.border_strong))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::same(6))
                                .show(ui, |ui| {
                                    ui.set_min_width(width - 36.0);
                                    if ui.button("  Upload Files…").clicked() {
                                        self.show_new_menu = false;
                                        self.pick_upload_files(ctx);
                                    }
                                    if ui.button("  Upload Folder…").clicked() {
                                        self.show_new_menu = false;
                                        self.pick_upload_folder(ctx);
                                    }
                                    ui.separator();
                                    if ui.button("  New Folder…").clicked() {
                                        self.show_new_menu = false;
                                        self.new_folder_name.clear();
                                        self.show_create_folder = true;
                                    }
                                });
                        });
                }

                ui.add_space(6.0);

                // Primary navigation items
                let nav_items: [(NavView, &str); 4] = [
                    (NavView::MyStorage, "My Storage"),
                    (NavView::Starred, "Starred"),
                    (NavView::Recent, "Recent"),
                    (NavView::Trash, "Trash"),
                ];
                for (nav, label) in nav_items {
                    let active = self.active_nav == nav;
                    let (outer, resp) =
                        ui.allocate_exact_size(Vec2::new(width, 35.0), Sense::click());
                    let r = outer.shrink2(Vec2::new(10.0, 2.0));
                    if active {
                        ui.painter().rect_filled(r, 7.0, p.accent_soft_bg);
                        ui.painter().rect_stroke(
                            r,
                            7.0,
                            Stroke::new(1.0, p.accent_soft_border),
                            egui::StrokeKind::Inside,
                        );
                    } else if resp.hovered() {
                        ui.painter().rect_filled(r, 7.0, p.card_hover_bg);
                    }
                    let icon_col = if active { p.accent_text } else { p.text_secondary };
                    let text_col = if active { p.text_primary } else { p.text_secondary };
                    let ip = Pos2::new(r.left() + 18.0, r.center().y);
                    match nav {
                        NavView::MyStorage => icons::draw_folder_filled(ui.painter(), ip, 14.5, icon_col),
                        NavView::Starred => icons::draw_star(ui.painter(), ip, 6.8, false, icon_col),
                        NavView::Recent => icons::draw_clock(ui.painter(), ip, 13.5, icon_col),
                        NavView::Trash => icons::draw_trash(ui.painter(), ip, 13.5, icon_col),
                        NavView::Folder(_) => {}
                    }
                    ui.painter().text(
                        Pos2::new(r.left() + 36.0, r.center().y),
                        Align2::LEFT_CENTER,
                        label,
                        FontId::proportional(13.0),
                        text_col,
                    );
                    if resp.clicked() {
                        self.active_nav = nav;
                        self.selected_ids.clear();
                    }
                }

                ui.add_space(10.0);
                // Divider above FOLDERS
                let (div_r, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
                ui.painter().line_segment(
                    [
                        Pos2::new(div_r.left() + 14.0, div_r.center().y),
                        Pos2::new(div_r.right() - 14.0, div_r.center().y),
                    ],
                    Stroke::new(1.0, p.border_subtle),
                );
                ui.add_space(6.0);

                // FOLDERS header row with collapse chevron & + button
                let (fh_rect, _) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::hover());
                ui.painter().text(
                    Pos2::new(fh_rect.left() + 16.0, fh_rect.center().y),
                    Align2::LEFT_CENTER,
                    "FOLDERS",
                    FontId::proportional(10.0),
                    p.text_muted,
                );
                let plus_rect = Rect::from_center_size(
                    Pos2::new(fh_rect.right() - 20.0, fh_rect.center().y),
                    Vec2::splat(20.0),
                );
                let plus_resp = ui.interact(plus_rect, Id::new("sb_add_folder"), Sense::click());
                if plus_resp.hovered() {
                    ui.painter().rect_filled(plus_rect, 4.0, p.card_hover_bg);
                }
                ui.painter().text(
                    plus_rect.center(),
                    Align2::CENTER_CENTER,
                    "+",
                    FontId::proportional(14.5),
                    p.text_secondary,
                );
                if plus_resp.clicked() {
                    self.new_folder_name.clear();
                    self.show_create_folder = true;
                }

                let chev_rect = Rect::from_center_size(
                    Pos2::new(plus_rect.left() - 14.0, fh_rect.center().y),
                    Vec2::splat(20.0),
                );
                let chev_resp = ui.interact(chev_rect, Id::new("sb_toggle_folders"), Sense::click());
                if chev_resp.hovered() {
                    ui.painter().rect_filled(chev_rect, 4.0, p.card_hover_bg);
                }
                ui.painter().text(
                    chev_rect.center(),
                    Align2::CENTER_CENTER,
                    if self.folders_expanded { "⌄" } else { "›" },
                    FontId::proportional(13.0),
                    p.text_secondary,
                );
                if chev_resp.clicked() {
                    self.folders_expanded = !self.folders_expanded;
                }

                // Footer strictly reserved at bottom so nothing overlaps
                let footer_h = 152.0;
                let list_h = (ui.available_height() - footer_h).max(20.0);

                ui.allocate_ui_with_layout(
                    Vec2::new(width, list_h),
                    Layout::top_down(Align::Min),
                    |ui| {
                        if self.folders_expanded {
                            ScrollArea::vertical()
                                .id_salt("nuva_folder_scroll")
                                .max_height(list_h)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    let mut open_id = None;
                                    let mut del_id = None;
                                    for folder in &self.folders {
                                        let active = self.active_nav == NavView::Folder(folder.id);
                                        let (outer, resp) = ui.allocate_exact_size(
                                            Vec2::new(width, 31.0),
                                            Sense::click(),
                                        );
                                        let r = outer.shrink2(Vec2::new(10.0, 1.5));
                                        if active {
                                            ui.painter().rect_filled(r, 6.0, p.accent_soft_bg);
                                        } else if resp.hovered() {
                                            ui.painter().rect_filled(r, 6.0, p.card_hover_bg);
                                        }
                                        icons::draw_folder_outline(
                                            ui.painter(),
                                            Pos2::new(r.left() + 18.0, r.center().y),
                                            13.0,
                                            if active { p.accent_text } else { p.text_secondary },
                                        );
                                        ui.painter().text(
                                            Pos2::new(r.left() + 34.0, r.center().y),
                                            Align2::LEFT_CENTER,
                                            &folder.name,
                                            FontId::proportional(12.5),
                                            if active { p.text_primary } else { p.text_secondary },
                                        );
                                        let live_cnt = self.folder_file_count(folder.id);
                                        let shown_cnt = if live_cnt > 0 { live_cnt } else { folder.display_count_hint };
                                        ui.painter().text(
                                            Pos2::new(r.right() - 10.0, r.center().y),
                                            Align2::RIGHT_CENTER,
                                            format!("{shown_cnt} files"),
                                            FontId::proportional(10.5),
                                            p.text_muted,
                                        );
                                        if resp.clicked() {
                                            open_id = Some(folder.id);
                                        }
                                        resp.context_menu(|ui| {
                                            if ui.button("Delete Folder").clicked() {
                                                del_id = Some(folder.id);
                                                ui.close_menu();
                                            }
                                        });
                                    }
                                    if let Some(id) = open_id {
                                        self.active_nav = NavView::Folder(id);
                                        self.selected_ids.clear();
                                    }
                                    if let Some(id) = del_id {
                                        self.folders.retain(|f| f.id != id);
                                        for f in &mut self.files {
                                            if f.folder_id == Some(id) {
                                                f.folder_id = None;
                                                f.trashed = true;
                                            }
                                        }
                                        if self.active_nav == NavView::Folder(id) {
                                            self.active_nav = NavView::MyStorage;
                                        }
                                        self.set_toast(ctx, "Folder moved to Trash");
                                    }
                                });
                        }
                    },
                );

                // Opaque bottom footer (Storage card + status row)
                let footer_rect = Rect::from_min_max(
                    Pos2::new(panel_rect.left(), panel_rect.bottom() - footer_h),
                    panel_rect.right_bottom(),
                );
                ui.painter().rect_filled(footer_rect, 0.0, p.sidebar_bg);
                ui.painter().line_segment(
                    [footer_rect.left_top(), footer_rect.right_top()],
                    Stroke::new(1.0, p.border_subtle),
                );

                // Storage card
                let card_rect = Rect::from_min_size(
                    Pos2::new(footer_rect.left() + 12.0, footer_rect.top() + 12.0),
                    Vec2::new(width - 24.0, 74.0),
                );
                ui.painter().rect_filled(card_rect, 8.0, p.card_bg);
                ui.painter().rect_stroke(
                    card_rect,
                    8.0,
                    Stroke::new(1.0, p.border_card),
                    egui::StrokeKind::Inside,
                );
                let used = self.total_used_bytes();
                ui.painter().text(
                    Pos2::new(card_rect.left() + 12.0, card_rect.top() + 18.0),
                    Align2::LEFT_CENTER,
                    format!("{} used · Unlimited", format_bytes(used)),
                    FontId::proportional(10.8),
                    p.text_secondary,
                );
                let bar = Rect::from_min_size(
                    Pos2::new(card_rect.left() + 12.0, card_rect.top() + 34.0),
                    Vec2::new(card_rect.width() - 24.0, 4.0),
                );
                ui.painter().rect_filled(bar, 2.0, p.border_strong);
                // Smooth subtle active fill representing Unlimited Telegram Cloud
                let frac = if self.storage_quota_bytes == 0 {
                    0.18
                } else {
                    (used as f32 / self.storage_quota_bytes as f32).clamp(0.03, 1.0)
                };
                let fill_bar = Rect::from_min_size(bar.min, Vec2::new(bar.width() * frac, bar.height()));
                ui.painter().rect_filled(fill_bar, 2.0, p.accent);
                let now_time = ctx.input(|i| i.time);
                motion::draw_shimmer_sweep(ui.painter(), bar, now_time, 3.6, 48);
                ui.painter().text(
                    Pos2::new(card_rect.right() - 12.0, card_rect.top() + 56.0),
                    Align2::RIGHT_CENTER,
                    "∞ Telegram",
                    FontId::proportional(10.2),
                    p.text_muted,
                );
                let opts_rect = Rect::from_min_size(
                    Pos2::new(card_rect.left() + 10.0, card_rect.top() + 46.0),
                    Vec2::new(110.0, 20.0),
                );
                let opts_resp = ui.interact(opts_rect, Id::new("storage_opts"), Sense::click());
                ui.painter().text(
                    Pos2::new(opts_rect.left() + 2.0, opts_rect.center().y),
                    Align2::LEFT_CENTER,
                    "Storage options",
                    FontId::proportional(11.0),
                    if opts_resp.hovered() { p.accent_hover } else { p.accent_text },
                );
                if opts_resp.clicked() {
                    self.show_storage_modal = true;
                }

                // Bottom status & Get Started with animated breathing dot
                let status_y = card_rect.bottom() + 22.0;
                motion::draw_breathing_dot(
                    ui.painter(),
                    Pos2::new(footer_rect.left() + 18.0, status_y),
                    3.2,
                    p.success,
                    now_time,
                );
                ui.painter().text(
                    Pos2::new(footer_rect.left() + 27.0, status_y),
                    Align2::LEFT_CENTER,
                    "Telegram Connected · Private & Secure",
                    FontId::proportional(10.0),
                    p.text_muted,
                );

                let gs_rect = Rect::from_min_size(
                    Pos2::new(footer_rect.right() - 92.0, status_y + 10.0),
                    Vec2::new(80.0, 22.0),
                );
                let gs_resp = ui.interact(gs_rect, Id::new("get_started_link"), Sense::click());
                ui.painter().text(
                    gs_rect.center(),
                    Align2::CENTER_CENTER,
                    "Get Started →",
                    FontId::proportional(11.0),
                    if gs_resp.hovered() { p.accent_hover } else { p.accent_text },
                );
                if gs_resp.clicked() {
                    self.show_get_started = true;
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
                        ui.label(RichText::new("Details").strong().size(14.0).color(p.text_primary));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add_space(10.0);
                            if ui.small_button("✕").clicked() {
                                self.show_info_panel = false;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                    egui::Frame::NONE.inner_margin(Margin::symmetric(14, 4)).show(ui, |ui| {
                        ui.label(RichText::new("Storage Provider").size(11.0).color(p.text_muted));
                        ui.label(RichText::new("Telegram Cloud (Phase 1)").size(12.5).color(p.text_primary));
                        ui.add_space(10.0);
                        ui.label(RichText::new("Total Files").size(11.0).color(p.text_muted));
                        ui.label(
                            RichText::new(format!("{}", self.files.iter().filter(|f| !f.trashed).count()))
                                .size(12.5)
                                .color(p.text_primary),
                        );
                        ui.add_space(10.0);
                        ui.label(RichText::new("Folders").size(11.0).color(p.text_muted));
                        ui.label(
                            RichText::new(format!("{}", self.folders.len()))
                                .size(12.5)
                                .color(p.text_primary),
                        );
                        ui.add_space(10.0);
                        ui.label(RichText::new("Used Storage").size(11.0).color(p.text_muted));
                        ui.label(
                            RichText::new(format!("{} · Unlimited ∞", format_bytes(self.total_used_bytes())))
                                .size(12.5)
                                .color(p.text_primary),
                        );
                        ui.add_space(10.0);
                        ui.label(RichText::new("Upcoming").size(11.0).color(p.text_muted));
                        ui.label(RichText::new("Google Drive (Phase 2)").size(12.0).color(p.accent_text));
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

                // Header Bar
                let (hdr, _) = ui.allocate_exact_size(
                    Vec2::new(area.width(), Palette::HEADER_HEIGHT),
                    Sense::hover(),
                );
                ui.painter().rect_filled(hdr, 0.0, p.header_bg);
                ui.painter().line_segment(
                    [hdr.left_bottom(), hdr.right_bottom()],
                    Stroke::new(1.0, p.border_subtle),
                );

                // Left Title + Breadcrumb
                let title = self.current_title();
                ui.painter().text(
                    Pos2::new(hdr.left() + 22.0, hdr.center().y - 9.0),
                    Align2::LEFT_CENTER,
                    &title,
                    FontId::proportional(15.5),
                    p.text_primary,
                );
                let sub = format!(
                    "My Storage  /  {}  ·  {} files · {} folders",
                    if self.active_nav == NavView::MyStorage { "All Files" } else { &title },
                    visible.len(),
                    if show_folders_section { self.folders.len() } else { 0 }
                );
                ui.painter().text(
                    Pos2::new(hdr.left() + 22.0, hdr.center().y + 11.0),
                    Align2::LEFT_CENTER,
                    sub,
                    FontId::proportional(10.8),
                    p.text_muted,
                );

                // Center Search Bar
                let sw = 380.0f32.min((hdr.width() - 420.0).max(180.0));
                let srect = Rect::from_center_size(hdr.center(), Vec2::new(sw, 34.0));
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
                        if self.is_oled { "Switched to Pure Black" } else { "Switched to White theme" },
                    );
                }

                let shield_rect = Rect::from_center_size(
                    Pos2::new(sun_rect.left() - 22.0, hdr.center().y),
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

                // Scrollable Workspace Body
                ScrollArea::vertical()
                    .id_salt("nuva_main_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let pad = 22.0;

                        // Toolbar Row
                        ui.add_space(14.0);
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

                                // Refresh
                                let (ref_r, ref_resp) =
                                    ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                                if ref_resp.hovered() {
                                    ui.painter().rect_filled(ref_r, 6.0, p.card_hover_bg);
                                }
                                icons::draw_refresh(ui.painter(), ref_r.center(), 14.0, p.text_secondary);
                                if ref_resp.clicked() {
                                    self.set_toast(ctx, "Synced with Telegram Cloud");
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
                                if self.view_mode == ViewMode::Grid {
                                    ui.painter().rect_filled(g_rect.shrink(3.0), 5.0, p.card_hover_bg);
                                } else {
                                    ui.painter().rect_filled(l_rect.shrink(3.0), 5.0, p.card_hover_bg);
                                }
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
                                    sort_r.center(),
                                    Align2::CENTER_CENTER,
                                    format!("↑↓  {}  ⌄", self.sort_order.label()),
                                    FontId::proportional(11.5),
                                    p.text_secondary,
                                );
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

                        // FOLDERS section
                        if show_folders_section && !self.folders.is_empty() {
                            ui.add_space(16.0);
                            ui.horizontal(|ui| {
                                ui.add_space(pad);
                                ui.label(RichText::new("FOLDERS").size(10.5).strong().color(p.text_muted));
                            });
                            ui.add_space(6.0);
                            let mut open_folder = None;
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
                                    let fr = fr_raw.translate(Vec2::new(0.0, -1.5 * f_hover));
                                    ui.painter().rect_filled(
                                        fr,
                                        9.0,
                                        if fresp.hovered() { p.card_hover_bg } else { p.card_bg },
                                    );
                                    let pointer = ctx.input(|i| i.pointer.hover_pos());
                                    motion::draw_spotlight_glow(ui.painter(), fr, pointer, p.accent, f_hover);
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
                                    ui.painter().text(
                                        Pos2::new(fr.left() + 48.0, fr.center().y - 8.0),
                                        Align2::LEFT_CENTER,
                                        &folder.name,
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
                                    if fresp.clicked() {
                                        open_folder = Some(folder.id);
                                    }
                                    ui.add_space(6.0);
                                }
                            });
                            if let Some(id) = open_folder {
                                self.active_nav = NavView::Folder(id);
                                self.selected_ids.clear();
                            }
                        }

                        // FILES section
                        ui.add_space(18.0);
                        ui.horizontal(|ui| {
                            ui.add_space(pad);
                            ui.label(RichText::new("FILES").size(10.5).strong().color(p.text_muted));
                        });
                        ui.add_space(6.0);

                        let mut clicked_preview = None;
                        let mut toggle_star = None;
                        let mut trash_id = None;
                        let mut restore_id = None;

                        if visible.is_empty() {
                            ui.add_space(22.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(match self.active_nav {
                                        NavView::Starred => "No starred files yet — click a star icon on any file.",
                                        NavView::Trash => "Trash is empty.",
                                        _ => "No files here yet. Drop files below or click + New.",
                                    })
                                    .size(13.0)
                                    .color(p.text_muted),
                                );
                            });
                            ui.add_space(22.0);
                        } else if self.view_mode == ViewMode::List {
                            for file in &visible {
                                let (rr, resp) = ui.allocate_exact_size(
                                    Vec2::new(area.width() - pad * 2.0, 42.0),
                                    Sense::click(),
                                );
                                let row = Rect::from_min_size(Pos2::new(rr.left() + pad, rr.top()), Vec2::new(area.width() - pad * 2.0, 38.0));
                                let selected = self.selected_ids.contains(&file.id);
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
                                if resp.clicked() {
                                    clicked_preview = Some(file.id);
                                }
                            }
                        } else {
                            let avail_w = (area.width() - pad * 2.0).max(300.0);
                            let gap = 16.0;
                            let cols = if avail_w >= 900.0 { 4 } else if avail_w >= 640.0 { 3 } else { 2 };
                            let card_w = (avail_w - gap * (cols as f32 - 1.0)) / cols as f32;
                            let thumb_h = (card_w * 0.54).clamp(112.0, 150.0);
                            let card_h = thumb_h + 48.0;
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
                                        let cr = cr_raw.translate(Vec2::new(0.0, -2.5 * c_hover));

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

                                        // Card footer
                                        ui.painter().text(
                                            Pos2::new(cr.left() + 12.0, tr.bottom() + 16.0),
                                            Align2::LEFT_CENTER,
                                            &file.name,
                                            FontId::proportional(12.2),
                                            p.text_primary,
                                        );
                                        ui.painter().text(
                                            Pos2::new(cr.left() + 12.0, cr.bottom() - 12.0),
                                            Align2::LEFT_CENTER,
                                            file.size_label(),
                                            FontId::proportional(10.5),
                                            p.text_muted,
                                        );
                                        ui.painter().text(
                                            Pos2::new(cr.right() - 12.0, cr.bottom() - 12.0),
                                            Align2::RIGHT_CENTER,
                                            &file.date_label,
                                            FontId::proportional(10.5),
                                            p.text_muted,
                                        );

                                        let pointer = ctx.input(|i| i.pointer.hover_pos());
                                        motion::draw_spotlight_glow(ui.painter(), cr, pointer, p.accent, c_hover * 0.85);
                                        ui.painter().rect_stroke(
                                            cr,
                                            Palette::CARD_RADIUS,
                                            Stroke::new(
                                                if selected { 1.4 } else { 1.0 + 0.35 * c_hover },
                                                if selected { p.accent } else if hovered { p.accent.gamma_multiply(0.6) } else { p.border_card },
                                            ),
                                            egui::StrokeKind::Inside,
                                        );

                                        if resp.clicked() {
                                            clicked_preview = Some(file.id);
                                        }
                                        resp.context_menu(|ui| {
                                            if ui.button("Preview").clicked() {
                                                clicked_preview = Some(file.id);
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
                            if let Some(f) = self.files.iter_mut().find(|f| f.id == id) {
                                f.last_opened = self.open_counter;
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

                        // Bottom Dashed Dropzone Card (matches reference image)
                        if self.active_nav != NavView::Trash {
                            ui.add_space(12.0);
                            let dz_w = (area.width() - pad * 2.0).max(260.0);
                            ui.horizontal(|ui| {
                                ui.add_space(pad);
                                let (dz_r, dz_resp) =
                                    ui.allocate_exact_size(Vec2::new(dz_w, 126.0), Sense::click());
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
                                let pointer = ctx.input(|i| i.pointer.hover_pos());
                                let dz_hover = motion::smooth_hover(
                                    ctx,
                                    Id::new("dz_hover_anim"),
                                    dz_resp.hovered() || self.is_dragging_files,
                                    0.18,
                                );
                                motion::draw_aurora_line(ui.painter(), dz_r, now_time, p.accent);
                                motion::draw_spotlight_glow(ui.painter(), dz_r, pointer, p.accent, 0.35 + dz_hover * 0.65);
                                icons::draw_dashed_rect(
                                    ui.painter(),
                                    dz_r,
                                    if dz_resp.hovered() || self.is_dragging_files {
                                        p.accent
                                    } else {
                                        p.border_strong
                                    },
                                    6.0,
                                    5.0,
                                );

                                let tray_box = Rect::from_center_size(
                                    Pos2::new(dz_r.center().x, dz_r.center().y - 22.0),
                                    Vec2::splat(38.0),
                                );
                                ui.painter().rect_filled(tray_box, 9.0, p.accent_soft_bg);
                                ui.painter().rect_stroke(
                                    tray_box,
                                    9.0,
                                    Stroke::new(1.0, p.accent_soft_border),
                                    egui::StrokeKind::Inside,
                                );
                                icons::draw_upload_tray(ui.painter(), tray_box.center(), 18.0, p.accent_text);

                                ui.painter().text(
                                    Pos2::new(dz_r.center().x, dz_r.center().y + 14.0),
                                    Align2::CENTER_CENTER,
                                    format!("Drop files here to upload to {}", self.current_title()),
                                    FontId::proportional(13.0),
                                    p.text_primary,
                                );
                                ui.painter().text(
                                    Pos2::new(dz_r.center().x, dz_r.center().y + 34.0),
                                    Align2::CENTER_CENTER,
                                    "or click the upload icon to browse from your device",
                                    FontId::proportional(11.0),
                                    p.text_muted,
                                );

                                if dz_resp.clicked() {
                                    self.pick_upload_files(ctx);
                                }
                            });
                        }
                        ui.add_space(24.0);
                    });
            });
    }

    fn draw_modals(&mut self, ctx: &egui::Context) {
        let p = self.palette;

        // Create Folder
        if self.show_create_folder {
            egui::Window::new("New Folder")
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

        // Storage Options Modal
        if self.show_storage_modal {
            egui::Window::new("Storage Options")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .fixed_size(Vec2::new(380.0, 190.0))
                .show(ctx, |ui| {
                    ui.label(RichText::new("Connected Cloud Drives").strong().color(p.text_primary));
                    ui.add_space(8.0);
                    ui.label(RichText::new("●  Telegram Cloud (Phase 1) — Active, Unlimited").color(p.success));
                    ui.label(RichText::new("○  Google Drive (Phase 2) — OAuth 2.0 adapter ready").color(p.text_secondary));
                    ui.add_space(12.0);
                    ui.label(RichText::new(format!("Total used: {} · Unlimited Telegram Cloud ∞", format_bytes(self.total_used_bytes()))).size(12.0).color(p.text_muted));
                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            self.show_storage_modal = false;
                        }
                    });
                });
        }

        // Privacy & Security Modal
        if self.show_security_modal {
            egui::Window::new("Private & Secure")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .fixed_size(Vec2::new(360.0, 160.0))
                .show(ctx, |ui| {
                    ui.label(RichText::new("Nuva Drive keeps your session and keys local on this device.").color(p.text_secondary));
                    ui.add_space(6.0);
                    ui.label(RichText::new("✓  Official Telegram MTProto API").color(p.success));
                    ui.label(RichText::new("✓  Private channels for every folder").color(p.success));
                    ui.label(RichText::new("✓  Zero third-party cloud storage middleman").color(p.success));
                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            self.show_security_modal = false;
                        }
                    });
                });
        }

        // Account Modal
        if self.show_account_modal {
            egui::Window::new("Nuva Drive Account")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .fixed_size(Vec2::new(340.0, 150.0))
                .show(ctx, |ui| {
                    ui.label(RichText::new("Local Workspace · Telegram Cloud").strong().color(p.text_primary));
                    ui.label(RichText::new("Status: Connected").color(p.success));
                    ui.add_space(8.0);
                    ui.label(RichText::new("Phase 2: Add Google Drive account via OAuth 2.0.").size(12.0).color(p.text_secondary));
                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            self.show_account_modal = false;
                        }
                    });
                });
        }

        // Get Started Modal
        if self.show_get_started {
            egui::Window::new("Get Started with Nuva Drive")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .fixed_size(Vec2::new(390.0, 195.0))
                .show(ctx, |ui| {
                    ui.label(RichText::new("1. Click + New or drag files directly into the dropzone.").color(p.text_secondary));
                    ui.label(RichText::new("2. Star important files to pin them to the Starred tab.").color(p.text_secondary));
                    ui.label(RichText::new("3. Press Ctrl+K anytime to quickly search files.").color(p.text_secondary));
                    ui.label(RichText::new("4. Toggle Grid/List view or Pure Black/White theme in the header.").color(p.text_secondary));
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

                let mut toggle_star_now = false;
                let mut open_external = false;
                let mut reveal_in_folder = false;

                egui::Window::new(format!("{}   ·   {}", file.name, file.ext_badge))
                    .id(Id::new("universal_preview_modal"))
                    .collapsible(false)
                    .resizable(true)
                    .order(egui::Order::Foreground)
                    .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                    .default_size(Vec2::new(820.0, 540.0))
                    .min_size(Vec2::new(520.0, 360.0))
                    .show(ctx, |ui| {
                        // Top preview toolbar
                        ui.horizontal(|ui| {
                            if let Some(idx) = current_idx {
                                if ui.add_enabled(idx > 0, egui::Button::new("◀ Prev")).clicked() {
                                    next_id = Some(visible[idx - 1].id);
                                }
                                if ui.add_enabled(idx + 1 < visible.len(), egui::Button::new("Next ▶")).clicked() {
                                    next_id = Some(visible[idx + 1].id);
                                }
                                ui.label(RichText::new(format!("{} / {}", idx + 1, visible.len())).size(11.5).color(p.text_muted));
                            }
                            if file.texture.is_some() {
                                ui.separator();
                                if ui.small_button("−").clicked() {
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
                                if ui.button("✕ Close").clicked() {
                                    close = true;
                                }
                                if ui.button(if file.starred { "★ Starred" } else { "☆ Star" }).clicked() {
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
                                    ScrollArea::both().max_height(content_h - 16.0).show(ui, |ui| {
                                        let base = Vec2::new(
                                            (ui.available_width() - 8.0).max(120.0),
                                            (content_h - 24.0).max(120.0),
                                        );
                                        let max_size = base * self.preview_zoom;
                                        ui.centered_and_justified(|ui| {
                                            ui.add(
                                                egui::Image::new(tex)
                                                    .max_size(max_size)
                                                    .corner_radius(CornerRadius::same(6)),
                                            );
                                        });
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

    fn open_path_externally(path: &Path) {
        #[cfg(target_os = "windows")]
        {
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", &path.to_string_lossy()])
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

    fn draw_toast(&mut self, ctx: &egui::Context) {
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
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(14, 9))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(msg)
                                    .size(12.5)
                                    .color(self.palette.text_primary.gamma_multiply(alpha_mul)),
                            );
                        });
                });
        }
    }
}

impl eframe::App for NuvaDriveApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_dropped_files(ctx);
        self.draw_sidebar(ctx);
        self.draw_main_area(ctx);
        self.draw_modals(ctx);
        self.draw_toast(ctx);
        // Keep ambient shimmer, breathing status dot & aurora line smooth
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    }
}
