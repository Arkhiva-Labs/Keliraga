#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

#[path = "desktop/view.rs"]
mod view;

use std::{
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    thread,
};

use anyhow::{Result, anyhow};
use eframe::egui::{self, Color32, ColorImage, TextureHandle, TextureOptions, Vec2};
use image::{Rgba, RgbaImage};
use keliraga::document::{Document, Preview};

const LOGO: &[u8] = include_bytes!("../../assets/brand/keliraga-symbol-ui.png");

fn preview_label(mode: Preview) -> &'static str {
    match mode {
        Preview::Composite => "Komposit",
        Preview::Source => "Sumber",
        Preview::Layer => "Layer",
        Preview::Coverage => "Cakupan",
        Preview::Difference => "Selisih",
    }
}

enum Outcome {
    Opened(Arc<Document>),
    Saved(PathBuf),
}

struct Studio {
    home: bool,

    recent: Vec<PathBuf>,
    document: Option<Arc<Document>>,
    preview: Preview,
    selected_layer: Option<usize>,

    diagnostics_tab: bool,
    compact_inspector: bool,
    zoom: f32,
    texture: Option<TextureHandle>,
    thumbnails: Vec<TextureHandle>,
    logo: TextureHandle,
    checker: TextureHandle,
    pending: Option<mpsc::Receiver<Result<Outcome>>>,
    waiting: &'static str,
    notice: Option<(bool, String)>,
}

impl Studio {
    fn new(ctx: &egui::Context, startup: Option<PathBuf>, icon: &egui::IconData) -> Self {
        view::configure(ctx);
        let logo = ctx.load_texture(
            "Keliraga symbol",
            ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            ),
            TextureOptions::LINEAR,
        );
        let dark = Color32::from_gray(41);
        let light = Color32::from_gray(54);
        let checker = ctx.load_texture(
            "Transparency",
            ColorImage::new([2, 2], vec![light, dark, dark, light]),
            TextureOptions::NEAREST_REPEAT,
        );
        let mut app = Self {
            home: true,

            recent: Vec::new(),
            document: None,
            preview: Preview::Source,
            selected_layer: None,

            diagnostics_tab: false,
            compact_inspector: false,
            zoom: 1.0,
            texture: None,
            thumbnails: Vec::new(),
            logo,
            checker,
            pending: None,
            waiting: "",
            notice: None,
        };
        if let Some(path) = startup {
            app.open(ctx, path);
        }
        app
    }

    fn set_home(&mut self, ctx: &egui::Context, home: bool) {
        self.home = home;
        let title = match (home, &self.document) {
            (false, Some(document)) => format!("Keliraga — {}", file_name(document.opened_from())),
            _ => "Keliraga".to_owned(),
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
    }

    fn start(
        &mut self,
        ctx: &egui::Context,
        label: &'static str,
        task: impl FnOnce() -> Result<Outcome> + Send + 'static,
    ) {
        if self.pending.is_some() {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        let repaint = ctx.clone();
        self.pending = Some(receiver);
        self.waiting = label;
        self.notice = None;
        thread::spawn(move || {
            let result = task();
            let _ = sender.send(result);
            repaint.request_repaint();
        });
    }

    fn open(&mut self, ctx: &egui::Context, path: PathBuf) {
        self.start(ctx, "Membuka aset…", move || {
            Ok(Outcome::Opened(Arc::new(Document::open(path)?)))
        });
    }

    fn reopen(&mut self, ctx: &egui::Context, path: PathBuf) {
        if self
            .document
            .as_ref()
            .is_some_and(|document| document.opened_from() == path)
        {
            self.set_home(ctx, false);
        } else {
            self.open(ctx, path);
        }
    }

    fn finish(&mut self, ctx: &egui::Context) {
        let Some(receiver) = &self.pending else {
            return;
        };
        let result = match receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err(anyhow!("Pekerjaan berhenti sebelum selesai"))
            }
        };
        self.pending = None;
        match result {
            Ok(Outcome::Opened(document)) => {
                self.preview = Preview::Composite;
                self.selected_layer = document.preferred_layer();

                self.diagnostics_tab = false;
                self.zoom = 1.0;
                self.thumbnails = document
                    .layers()
                    .iter()
                    .enumerate()
                    .map(|(index, _)| {
                        ctx.load_texture(
                            "Layer preview",
                            layer_thumbnail(
                                document
                                    .layer_raster(index)
                                    .expect("layer index from document"),
                            ),
                            TextureOptions::LINEAR,
                        )
                    })
                    .collect();
                self.recent.retain(|path| path != document.opened_from());
                self.recent.insert(0, document.opened_from().to_path_buf());
                self.recent.truncate(5);
                self.document = Some(document);
                self.set_home(ctx, false);
                self.update_texture(ctx);
            }
            Ok(Outcome::Saved(path)) => {
                self.notice = Some((false, format!("Tersimpan di {}", path.display())));
            }
            Err(error) => self.notice = Some((true, format!("{error:#}"))),
        }
    }

    fn update_texture(&mut self, ctx: &egui::Context) {
        let Some(document) = &self.document else {
            return;
        };
        let limit = ctx.input(|input| input.max_texture_side).clamp(1, 4096) as u32;
        let pixels = document.preview(self.preview, self.selected_layer, limit);
        let pixels = rgba(&pixels, limit);
        if let Some(texture) = self.texture.as_mut() {
            texture.set(pixels, TextureOptions::LINEAR);
        } else {
            self.texture =
                Some(ctx.load_texture("Keliraga canvas", pixels, TextureOptions::LINEAR));
        }
    }

    fn select_preview(&mut self, ctx: &egui::Context, preview: Preview) {
        if self.preview != preview {
            self.preview = preview;

            self.zoom = 1.0;
            self.update_texture(ctx);
        }
    }

    fn select_layer(&mut self, ctx: &egui::Context, index: usize) {
        let changed = self.selected_layer.replace(index) != Some(index);
        if self.preview != Preview::Layer {
            self.select_preview(ctx, Preview::Layer);
        } else if changed {
            self.update_texture(ctx);
        }
    }

    fn pick_image(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PNG / WebP", &["png", "webp"])
            .pick_file()
        {
            self.open(ctx, path);
        }
    }

    fn pick_package(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Pilih folder paket .kir")
            .pick_folder()
        {
            self.open(ctx, path);
        }
    }

    fn save_package(&mut self, ctx: &egui::Context, document: Arc<Document>) {
        if let Some(folder) = rfd::FileDialog::new()
            .set_title("Pilih folder tujuan dokumen")
            .pick_folder()
        {
            self.save_to_folder(ctx, document, folder);
        }
    }

    fn save_to_folder(&mut self, ctx: &egui::Context, document: Arc<Document>, folder: PathBuf) {
        let selected = self.selected_layer;
        self.start(ctx, "Menyimpan dokumen…", move || {
            let path = available_path(&folder, "Keliraga", ".kir")?;
            document.save(&path, selected)?;
            Ok(Outcome::Saved(path))
        });
    }

    fn export(&mut self, ctx: &egui::Context, document: Arc<Document>) {
        if let Some(folder) = rfd::FileDialog::new()
            .set_title("Pilih folder tujuan ekspor")
            .pick_folder()
        {
            self.start(ctx, "Mengekspor hasil…", move || {
                let path = available_path(&folder, "Keliraga-render", ".png")?;
                document.export_composite(&path)?;
                Ok(Outcome::Saved(path))
            });
        }
    }
}

impl eframe::App for Studio {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.finish(ctx);
        self.show(ctx);
    }
}

fn preview_dimensions((w, h): (u32, u32), limit: u32) -> Option<(u32, u32)> {
    let longer = w.max(h);
    (longer > limit).then(|| {
        let scale = |side| ((u64::from(side) * u64::from(limit) / u64::from(longer)) as u32).max(1);
        (scale(w), scale(h))
    })
}

fn resized_rgba(image: &RgbaImage, limit: u32) -> Option<RgbaImage> {
    preview_dimensions(image.dimensions(), limit)
        .map(|(w, h)| image::imageops::resize(image, w, h, image::imageops::FilterType::Triangle))
}

fn rgba(image: &RgbaImage, limit: u32) -> ColorImage {
    let resized = resized_rgba(image, limit);
    let image = resized.as_ref().unwrap_or(image);
    ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    )
}

fn layer_thumbnail(image: &RgbaImage) -> ColorImage {
    const SIDE: u32 = 48;
    let mut thumbnail = RgbaImage::from_fn(SIDE, SIDE, |x, y| {
        let shade = if (x / 8 + y / 8) % 2 == 0 { 47 } else { 56 };
        Rgba([shade, shade, shade, 255])
    });
    let resized = resized_rgba(image, SIDE - 4);
    let raster = resized.as_ref().unwrap_or(image);
    let x = i64::from((SIDE - raster.width()) / 2);
    let y = i64::from((SIDE - raster.height()) / 2);
    image::imageops::overlay(&mut thumbnail, raster, x, y);
    rgba(&thumbnail, SIDE)
}

fn available_path(folder: &Path, name: &str, suffix: &str) -> Result<PathBuf> {
    for index in 1..=1000 {
        let candidate = if index == 1 {
            format!("{name}{suffix}")
        } else {
            format!("{name}-{index}{suffix}")
        };
        let path = folder.join(candidate);
        if !path.try_exists()? {
            return Ok(path);
        }
    }
    Err(anyhow!(
        "Folder tujuan sudah berisi terlalu banyak ekspor Keliraga"
    ))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

fn main() -> eframe::Result {
    let startup = std::env::args_os().nth(1).map(PathBuf::from);
    let icon = Arc::new(eframe::icon_data::from_png_bytes(LOGO).expect("embedded Keliraga symbol"));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(Vec2::new(1120.0, 820.0))
            .with_min_inner_size(Vec2::new(600.0, 420.0))
            .with_icon(icon.clone()),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Keliraga",
        options,
        Box::new(move |cc| Ok(Box::new(Studio::new(&cc.egui_ctx, startup, &icon)))),
    );
    if let Err(error) = &result {
        rfd::MessageDialog::new()
            .set_title("Keliraga")
            .set_level(rfd::MessageLevel::Error)
            .set_description(format!("Aplikasi gagal dibuka.\n{error}"))
            .show();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape};
    use std::time::{Duration, Instant};

    fn frame(
        studio: &mut Studio,
        ctx: &egui::Context,
        size: Vec2,
        events: Vec<Event>,
    ) -> egui::FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ctx| {
                studio.finish(ctx);
                studio.show(ctx);
            },
        )
    }

    fn label_position(output: &egui::FullOutput, label: &str) -> Option<Pos2> {
        output
            .shapes
            .iter()
            .find_map(|painted| match &painted.shape {
                Shape::Text(text) if text.galley.job.text == label => {
                    Some(text.pos + text.galley.rect.center().to_vec2())
                }
                _ => None,
            })
    }

    fn click_label(studio: &mut Studio, ctx: &egui::Context, size: Vec2, label: &str) {
        let output = frame(studio, ctx, size, Vec::new());
        let pos =
            label_position(&output, label).unwrap_or_else(|| panic!("{label} is not displayed"));
        for pressed in [true, false] {
            let event = Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            frame(studio, ctx, size, vec![Event::PointerMoved(pos), event]);
        }
    }

    #[test]
    fn welcome_preserves_the_document_when_returning_from_recent() {
        let ctx = egui::Context::default();
        let icon = eframe::icon_data::from_png_bytes(LOGO).unwrap();
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("reference.png");
        RgbaImage::from_pixel(4, 3, Rgba([12, 34, 56, 255]))
            .save(&path)
            .unwrap();
        let mut studio = Studio::new(&ctx, None, &icon);
        let regular = egui::vec2(1120.0, 820.0);
        let compact = egui::vec2(600.0, 420.0);
        assert!(studio.home);
        assert!(studio.document.is_none());
        assert!(studio.recent.is_empty());
        let start = frame(&mut studio, &ctx, regular, Vec::new());
        assert!(label_position(&start, "Buka aset").is_some());

        studio.open(&ctx, path.clone());
        let deadline = Instant::now() + Duration::from_secs(3);
        while studio.home && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
            frame(&mut studio, &ctx, regular, Vec::new());
        }
        assert!(!studio.home);
        assert_eq!(studio.recent.as_slice(), std::slice::from_ref(&path));

        let document = studio.document.clone().unwrap();
        click_label(&mut studio, &ctx, regular, "Layer");
        click_label(&mut studio, &ctx, regular, "Beranda");
        assert!(studio.home);
        click_label(&mut studio, &ctx, regular, &file_name(&path));
        assert!(!studio.home);
        assert!(Arc::ptr_eq(studio.document.as_ref().unwrap(), &document));
        assert!(studio.pending.is_none());
        assert!(studio.preview == Preview::Layer);

        let output = frame(&mut studio, &ctx, compact, Vec::new());
        assert!(label_position(&output, "Properti").is_none());
        click_label(&mut studio, &ctx, compact, "Inspektor");
        let output = frame(&mut studio, &ctx, compact, Vec::new());
        assert!(label_position(&output, "Properti").is_some());
    }

    #[test]
    fn png_import_select_save_and_reopen_through_studio() {
        let folder = tempfile::tempdir().unwrap();
        let source = folder.path().join("reference.png");
        let image = RgbaImage::from_fn(4, 3, |x, y| {
            Rgba([(x * 29) as u8, 37, 124, (y * 127) as u8])
        });
        image.save(&source).unwrap();
        let bytes = std::fs::read(&source).unwrap();
        let ctx = egui::Context::default();
        let icon = eframe::icon_data::from_png_bytes(LOGO).unwrap();
        let size = egui::vec2(1120.0, 820.0);
        let mut studio = Studio::new(&ctx, Some(source), &icon);

        fn finish_task(studio: &mut Studio, ctx: &egui::Context, size: Vec2) {
            let deadline = Instant::now() + Duration::from_secs(5);
            while studio.pending.is_some() && Instant::now() < deadline {
                frame(studio, ctx, size, Vec::new());
                thread::sleep(Duration::from_millis(5));
            }
            assert!(studio.pending.is_none());
            assert!(
                !studio.notice.as_ref().is_some_and(|(error, _)| *error),
                "{:?}",
                studio.notice
            );
        }

        finish_task(&mut studio, &ctx, size);
        assert_eq!(studio.document.as_ref().unwrap().layers().len(), 1);
        click_label(&mut studio, &ctx, size, "Gambar sumber");
        assert!(studio.preview == Preview::Layer);
        let document = studio.document.clone().unwrap();
        assert_eq!(
            document.preview(Preview::Layer, studio.selected_layer, 1024),
            image
        );
        studio.save_to_folder(&ctx, document, folder.path().to_owned());
        finish_task(&mut studio, &ctx, size);

        let package = folder.path().join("Keliraga.kir");
        assert_eq!(
            std::fs::read(package.join("source/original.png")).unwrap(),
            bytes
        );
        studio.open(&ctx, package.clone());
        finish_task(&mut studio, &ctx, size);
        let restored = studio.document.as_ref().unwrap();
        assert_eq!(restored.opened_from(), package);
        let selected = studio.selected_layer.unwrap();
        assert_eq!(restored.layers()[selected].id, "source-image");
        assert_eq!(
            restored.preview(Preview::Layer, Some(selected), 1024),
            image
        );
    }
}
