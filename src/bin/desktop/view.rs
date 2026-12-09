use std::sync::Arc;

use eframe::egui::{
    self, Align, Button, Color32, Frame, Image, Label, Layout, Margin, Pos2, Rect, RichText,
    ScrollArea, Sense, Stroke, StrokeKind, TextureHandle, Ui, Vec2,
};

use super::{Document, Preview, Studio, file_name, preview_label};

const PANEL: Color32 = Color32::from_gray(43);
const WORKSPACE: Color32 = Color32::from_gray(36);
const CANVAS: Color32 = Color32::from_gray(34);
const LINE: Color32 = Color32::from_gray(69);
const TEXT: Color32 = Color32::from_gray(239);
const MUTED: Color32 = Color32::from_gray(183);
const HOVER: Color32 = Color32::from_gray(54);
const ACTIVE: Color32 = Color32::from_rgb(53, 77, 96);
const FOCUS: Color32 = Color32::from_rgb(141, 184, 217);
const WARNING: Color32 = Color32::from_rgb(236, 196, 146);

pub(super) fn configure(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(6.0, 5.0);
    style.spacing.button_padding = Vec2::new(8.0, 3.0);
    style.spacing.interact_size = Vec2::new(28.0, 26.0);
    style.visuals.panel_fill = PANEL;
    style.visuals.window_fill = PANEL;
    style.visuals.extreme_bg_color = CANVAS;
    style.visuals.faint_bg_color = HOVER;
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.window_corner_radius = 3.into();
    style.visuals.selection.bg_fill = ACTIVE;
    style.visuals.selection.stroke = Stroke::new(1.0, FOCUS);

    let widgets = &mut style.visuals.widgets;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    for widget in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
    ] {
        widget.corner_radius = 2.into();
        widget.expansion = 0.0;
    }
    widgets.inactive.weak_bg_fill = PANEL;
    widgets.inactive.bg_fill = PANEL;
    widgets.inactive.bg_stroke = Stroke::new(1.0, LINE);
    widgets.hovered.bg_fill = HOVER;
    widgets.hovered.weak_bg_fill = HOVER;
    widgets.hovered.bg_stroke = Stroke::new(1.0, FOCUS);
    widgets.active.bg_fill = ACTIVE;
    widgets.active.weak_bg_fill = ACTIVE;
    widgets.active.bg_stroke = Stroke::new(1.0, FOCUS);
    ctx.set_style(style);
}

impl Studio {
    pub(super) fn show(&mut self, ctx: &egui::Context) {
        self.handle_input(ctx);
        self.status_bar(ctx);
        if self.home {
            self.welcome(ctx);
        } else if let Some(document) = self.document.clone() {
            let compact = ctx.screen_rect().width() <= 790.0;
            self.toolbar(ctx, &document, compact);
            self.layers_panel(ctx, &document, compact);
            if !compact || self.compact_inspector {
                self.inspector(ctx, &document);
            }
            self.canvas(ctx, &document);
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() {
            return;
        }
        let (image_shortcut, package_shortcut) = ctx.input_mut(|input| {
            let package = input.consume_key(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::O,
            );
            let image = !package && input.consume_key(egui::Modifiers::COMMAND, egui::Key::O);
            (image, package)
        });
        if image_shortcut {
            self.pick_image(ctx);
        } else if package_shortcut {
            self.pick_package(ctx);
        }

        if self.home && self.pending.is_none() {
            let dropped = ctx.input(|input| input.raw.dropped_files.first().cloned());
            if let Some(file) = dropped {
                if let Some(path) = file.path
                    && path
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(|ext| {
                            ext.eq_ignore_ascii_case("png") || ext.eq_ignore_ascii_case("webp")
                        })
                {
                    self.open(ctx, path);
                } else {
                    self.notice =
                        Some((true, "Seret gambar PNG atau WebP untuk membukanya.".into()));
                }
            }
        }
    }

    fn status_bar(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .frame(
                surface(PANEL)
                    .inner_margin(Margin::symmetric(9, 3))
                    .stroke(Stroke::new(1.0, LINE)),
            )
            .show(ctx, |ui| {
                ui.set_min_height(18.0);
                ui.horizontal(|ui| {
                    if self.pending.is_some() {
                        ui.add(egui::Spinner::new().size(12.0));
                        ui.label(RichText::new(self.waiting).size(11.0));
                    } else if self.home {
                        ui.label(RichText::new("Siap").color(MUTED).size(11.0));
                    } else if let Some(document) = &self.document {
                        let status = format!(
                            "{} · {} layer",
                            document.format_label(),
                            document.layers().len()
                        );
                        ui.label(RichText::new(status).color(MUTED).size(11.0));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !self.home
                            && let Some(document) = &self.document
                        {
                            let [width, height] = document.dimensions();
                            ui.label(
                                RichText::new(format!("{width} × {height} · sRGB"))
                                    .color(MUTED)
                                    .size(11.0),
                            );
                        }
                        if let Some((error, message)) = &self.notice {
                            ui.add(
                                Label::new(RichText::new(message).size(11.0).color(if *error {
                                    WARNING
                                } else {
                                    MUTED
                                }))
                                .truncate(),
                            )
                            .on_hover_text(message);
                        }
                    });
                });
            });
    }

    fn welcome(&mut self, ctx: &egui::Context) {
        let idle = self.pending.is_none();
        let dragging = ctx.input(|input| !input.raw.hovered_files.is_empty());
        egui::CentralPanel::default()
            .frame(surface(WORKSPACE))
            .show(ctx, |ui| {
                let width = (ui.available_width() - 36.0).clamp(1.0, 716.0);
                let top = ((ui.available_height() - 247.0) * 0.47).max(12.0);
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(top);
                            let layout = ui.allocate_ui_with_layout(
                                Vec2::new(width, 0.0),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.set_width(width);
                                    ui.spacing_mut().item_spacing.x = 34.0;
                                    ui.columns(2, |columns| {
                                        let open = &mut columns[0];
                                        open.spacing_mut().item_spacing.x = 6.0;
                                        open.horizontal(|ui| {
                                            ui.add(texture(&self.logo, Vec2::splat(21.0)));
                                            ui.label(RichText::new("Buka aset").strong());
                                        });
                                        open.separator();
                                        if welcome_action(open, idle, "Buka gambar…", "PNG, WebP")
                                            .on_hover_text("Ctrl+O")
                                            .clicked()
                                        {
                                            self.pick_image(ctx);
                                        }
                                        open.separator();
                                        if welcome_action(
                                            open,
                                            idle,
                                            "Buka dokumen…",
                                            "Folder .kir",
                                        )
                                        .on_hover_text("Ctrl+Shift+O")
                                        .clicked()
                                        {
                                            self.pick_package(ctx);
                                        }
                                        open.separator();
                                        let recent = &mut columns[1];
                                        recent.spacing_mut().item_spacing.x = 6.0;
                                        recent.allocate_ui_with_layout(
                                            Vec2::new(recent.available_width(), 21.0),
                                            Layout::left_to_right(Align::Center),
                                            |ui| {
                                                ui.label(RichText::new("Terakhir dibuka").strong())
                                            },
                                        );
                                        recent.separator();
                                        if self.recent.is_empty() {
                                            recent.label(
                                                RichText::new(
                                                    "Belum ada aset yang dibuka di sesi ini.",
                                                )
                                                .size(12.0)
                                                .color(MUTED),
                                            );
                                        }
                                        let mut selected = None;
                                        for path in &self.recent {
                                            if recent
                                                .add_enabled(
                                                    idle,
                                                    Button::new(file_name(path))
                                                        .frame_when_inactive(false)
                                                        .truncate(),
                                                )
                                                .on_hover_text(path.display().to_string())
                                                .clicked()
                                            {
                                                selected = Some(path.clone());
                                            }
                                        }
                                        if let Some(path) = selected {
                                            self.reopen(ctx, path);
                                        }
                                    });
                                    ui.add_space(9.0);
                                    ui.separator();
                                    let hint = if dragging {
                                        "Lepaskan gambar untuk membukanya."
                                    } else {
                                        "Seret gambar PNG atau WebP ke sini untuk membukanya."
                                    };
                                    ui.label(RichText::new(hint).size(12.0).color(if dragging {
                                        FOCUS
                                    } else {
                                        MUTED
                                    }));
                                },
                            );
                            if dragging {
                                ui.painter().rect_stroke(
                                    layout.response.rect.expand(9.0),
                                    2,
                                    Stroke::new(1.0, FOCUS),
                                    StrokeKind::Outside,
                                );
                            }
                            ui.add_space(14.0);
                        });
                    });
            });
    }

    fn toolbar(&mut self, ctx: &egui::Context, document: &Arc<Document>, compact: bool) {
        let idle = self.pending.is_none();

        egui::TopBottomPanel::top("file-toolbar")
            .frame(
                surface(PANEL)
                    .inner_margin(Margin::symmetric(8, 4))
                    .stroke(Stroke::new(1.0, LINE)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.menu_button("Buka…", |ui| {
                        if file_action(ui, idle, "Buka gambar…")
                            .on_hover_text("Ctrl+O")
                            .clicked()
                        {
                            ui.close();
                            self.pick_image(ctx);
                        }
                        if file_action(ui, idle, "Buka dokumen…")
                            .on_hover_text("Ctrl+Shift+O")
                            .clicked()
                        {
                            ui.close();
                            self.pick_package(ctx);
                        }
                    });
                    ui.separator();
                    if file_action(ui, idle, "Simpan…").clicked() {
                        self.save_package(ctx, document.clone());
                    }
                    if file_action(ui, idle, "Ekspor…")
                        .on_hover_text("Ekspor komposit ke PNG.")
                        .clicked()
                    {
                        self.export(ctx, document.clone());
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if file_action(ui, idle, "Beranda").clicked() {
                            self.set_home(ctx, true);
                        }
                        if compact && tab(ui, self.compact_inspector, "Inspektor", true).clicked() {
                            self.compact_inspector = !self.compact_inspector;
                        }
                    });
                });
            });
    }

    fn layers_panel(&mut self, ctx: &egui::Context, document: &Document, compact: bool) {
        let width = if compact {
            (ctx.screen_rect().width() * 0.24).clamp(132.0, 165.0)
        } else {
            (ctx.screen_rect().width() * 0.164).clamp(163.0, 211.0)
        };
        egui::SidePanel::left("layers")
            .resizable(false)
            .exact_width(width)
            .frame(surface(PANEL).inner_margin(Margin::symmetric(0, 4)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.label(RichText::new("Layers").strong().size(12.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(document.layers().len().to_string())
                                .color(MUTED)
                                .size(11.0),
                        );
                    });
                });
                ui.separator();
                ScrollArea::vertical()
                    .id_salt("layer-list")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let mut selected = None;
                        for (index, layer) in document.layers().iter().enumerate() {
                            let id = layer.id;
                            let label = layer_label(id);
                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                let row = Button::image_and_text(
                                    texture(&self.thumbnails[index], Vec2::splat(22.0)),
                                    RichText::new(label).size(12.0),
                                )
                                .frame_when_inactive(self.selected_layer == Some(index))
                                .selected(self.selected_layer == Some(index))
                                .min_size(Vec2::new(ui.available_width(), 29.0))
                                .truncate();
                                if ui.add(row).on_hover_text(id).clicked() {
                                    selected = Some(index);
                                }
                            });
                        }
                        if let Some(index) = selected {
                            self.select_layer(ctx, index);
                        }
                    });
            });
    }

    fn inspector(&mut self, ctx: &egui::Context, document: &Document) {
        egui::SidePanel::right("inspector")
            .resizable(false)
            .exact_width((ctx.screen_rect().width() * 0.19).clamp(208.0, 254.0))
            .frame(surface(PANEL).inner_margin(Margin::symmetric(8, 3)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if tab(ui, !self.diagnostics_tab, "Properti", true).clicked() {
                        self.diagnostics_tab = false;
                    }

                    if tab(ui, self.diagnostics_tab, "Diagnostik", true).clicked() {
                        self.diagnostics_tab = true;
                    }
                });
                ui.separator();
                ScrollArea::vertical()
                    .id_salt("inspector-scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.diagnostics_tab {
                            Self::diagnostics(ui, document);
                        } else {
                            properties(ui, document, self.selected_layer);
                        }
                    });
            });
    }

    fn diagnostics(ui: &mut Ui, document: &Document) {
        let [width, height] = document.dimensions();
        ui.label(RichText::new("Rekonstruksi").strong());
        property(
            ui,
            "Piksel sumber",
            grouped(u64::from(width) * u64::from(height)),
        );
        property(ui, "Piksel RGBA berbeda", "0");
    }

    fn canvas(&mut self, ctx: &egui::Context, document: &Document) {
        egui::CentralPanel::default()
            .frame(surface(CANVAS))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(5, 3))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for target in [
                                Preview::Composite,
                                Preview::Source,
                                Preview::Layer,
                                Preview::Coverage,
                                Preview::Difference,
                            ] {
                                if tab(ui, self.preview == target, preview_label(target), true)
                                    .clicked()
                                {
                                    self.select_preview(ctx, target);
                                }
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if file_action(ui, self.zoom < 3.0, "+")
                                    .on_hover_text("Perbesar")
                                    .clicked()
                                {
                                    self.zoom = (self.zoom + 0.5).min(3.0);
                                }
                                let fit = if self.zoom == 1.0 {
                                    "Pas".into()
                                } else {
                                    format!("{:.0}%", self.zoom * 100.0)
                                };
                                if file_action(ui, true, &fit)
                                    .on_hover_text("Paskan ke kanvas")
                                    .clicked()
                                {
                                    self.zoom = 1.0;
                                }
                                if file_action(ui, self.zoom > 1.0, "−")
                                    .on_hover_text("Perkecil")
                                    .clicked()
                                {
                                    self.zoom = (self.zoom - 0.5).max(1.0);
                                }
                            });
                        });
                    });
                ui.separator();
                if let Some(image) = &self.texture {
                    let available = ui.available_size().max(Vec2::ZERO);
                    let bounds = (available - Vec2::splat(24.0)).max(Vec2::ZERO);
                    let [w, h] = document.dimensions();
                    let pixels = egui::vec2(w as f32, h as f32) / ui.ctx().pixels_per_point();
                    let scale = (bounds.x / pixels.x).min(bounds.y / pixels.y).min(1.0);
                    let size = pixels * (scale * self.zoom);
                    if self.zoom > 1.0 {
                        ScrollArea::both()
                            .id_salt("canvas-scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                paint_image(
                                    ui,
                                    image,
                                    &self.checker,
                                    available.max(size + Vec2::splat(24.0)),
                                    size,
                                );
                            });
                    } else {
                        paint_image(ui, image, &self.checker, available, size);
                    }
                }
            });
    }
}

fn surface(fill: Color32) -> Frame {
    Frame::new().fill(fill)
}

fn texture(handle: &TextureHandle, bounds: Vec2) -> Image<'static> {
    let size = handle.size_vec2();
    let scale = (bounds.x / size.x).min(bounds.y / size.y);
    Image::from_texture((handle.id(), size * scale))
}

fn file_action(ui: &mut Ui, enabled: bool, name: &str) -> egui::Response {
    ui.add_enabled(
        enabled,
        Button::new(RichText::new(name).size(12.0)).frame_when_inactive(false),
    )
}

fn welcome_action(ui: &mut Ui, enabled: bool, name: &str, detail: &str) -> egui::Response {
    ui.horizontal(|ui| {
        let hit = file_action(ui, enabled, name);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(detail).size(12.0).color(MUTED));
        });
        hit
    })
    .inner
}

fn tab(ui: &mut Ui, selected: bool, label: &str, enabled: bool) -> egui::Response {
    let button = Button::new(RichText::new(label).size(12.0))
        .selected(selected)
        .frame_when_inactive(false);
    let response = ui.add_enabled(enabled, button);
    if selected {
        let rect = response.rect;
        ui.painter()
            .hline(rect.x_range(), rect.bottom(), Stroke::new(1.5, FOCUS));
    }
    response
}

fn properties(ui: &mut Ui, document: &Document, selected_layer: Option<usize>) {
    if let Some(index) = selected_layer {
        let layer = &document.layers()[index];
        let [width, height] = layer.dimensions;
        ui.label(RichText::new(layer_label(layer.id)).strong());
        property(
            ui,
            "Piksel terlihat",
            format!("{} px", grouped(layer.visible_pixels as u64)),
        );
        property(ui, "Crop", format!("{width} × {height} px"));
        property(ui, "Origin sumber", "0, 0");
        ui.add_space(8.0);
    }
    ui.label(RichText::new("Aset").strong())
        .on_hover_text(document.opened_from().display().to_string());
    let [width, height] = document.dimensions();
    property(ui, "Ukuran kanvas", format!("{width} × {height} px"));
    property(ui, "Format", document.format_label());
    property(ui, "Ruang warna kerja", "sRGB");
}

fn property(ui: &mut Ui, label: &str, value: impl Into<egui::WidgetText>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(MUTED).size(12.0));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(Label::new(value).truncate());
        });
    });
    ui.separator();
}

fn grouped(count: u64) -> String {
    let digits = count.to_string();
    let mut output = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            output.push('.');
        }
        output.push(digit);
    }
    output
}

fn layer_label(id: &str) -> &str {
    match id {
        "source-image" => "Gambar sumber",
        other => other,
    }
}

fn paint_image(
    ui: &mut Ui,
    image: &TextureHandle,
    checker: &TextureHandle,
    available: Vec2,
    size: Vec2,
) {
    let (rect, _) = ui.allocate_exact_size(available, Sense::hover());
    if size.x > 0.0 && size.y > 0.0 {
        let canvas = Rect::from_center_size(rect.center(), size);
        ui.painter().image(
            checker.id(),
            canvas,
            Rect::from_min_size(Pos2::ZERO, size / 14.0),
            Color32::WHITE,
        );
        ui.painter().image(
            image.id(),
            canvas,
            Rect::from_min_max(Pos2::ZERO, egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        ui.painter()
            .rect_stroke(canvas, 0, Stroke::new(1.0, LINE), StrokeKind::Outside);
    }
}
