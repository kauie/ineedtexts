impl App {
    fn archive(&mut self, ui: &mut Ui) {
        if let Some(n) = &mut self.opened {
            let mut back = false;
            ui.horizontal_wrapped(|ui| {
                if ui.button("Cancel").clicked() {
                    back = true
                }
                ui.text_edit_singleline(&mut n.name);
                if primary(ui, "Save changes") {
                    match n.save() {
                        Ok(()) => {
                            if n.id == self.note.id {
                                self.note = n.clone();
                                self.held = false;
                                self.view.clone_from(&n.text)
                            }
                            back = true
                        }
                        Err(e) => self.msg = e,
                    }
                }
            });
            if back {
                self.opened = None;
                self.past = history();
                return;
            }
            if let Some(n) = &mut self.opened {
                ScrollArea::vertical().show(ui, |ui| {
                    ui.add(
                        TextEdit::multiline(&mut n.text)
                            .desired_width(f32::INFINITY)
                            .font(FontId::proportional(self.p.size)),
                    );
                });
            }
            return;
        }
        ui.heading("History");
        ui.add_space(8.);
        ui.add(
            TextEdit::singleline(&mut self.filter)
                .hint_text("Search titles and transcripts")
                .desired_width(f32::INFINITY),
        );
        ui.add_space(8.);
        if self.past.is_empty() {
            ui.label("Your classes will appear here after you start a session.");
        }
        let mut remove = None;
        ScrollArea::vertical().show(ui, |ui| {
            for (i, n) in self.past.iter().enumerate() {
                let query = self.filter.to_lowercase();
                if !n.name.to_lowercase().contains(&query)
                    && !n.text.to_lowercase().contains(&query)
                {
                    continue;
                }
                let active = n.id == self.note.id && (self.job.is_some() || self.editor.is_some());
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        ui.strong(&n.name);
                        if active {
                            ui.label("Open in Live");
                        } else {
                            if ui.button("Open & edit").clicked() {
                                self.opened = Some(n.clone());
                                self.deleting = None
                            }
                            if self.deleting == Some(i) {
                                if ui.button("Delete permanently").clicked() {
                                    remove = Some(i)
                                }
                                if ui.button("Cancel").clicked() {
                                    self.deleting = None
                                }
                            } else if ui.button("Delete").clicked() {
                                self.deleting = Some(i)
                            }
                        }
                    });
                    ui.label(
                        RichText::new(n.text.chars().take(110).collect::<String>())
                            .color(muted(ui)),
                    );
                    ui.separator();
                });
            }
        });
        if let Some(i) = remove {
            match fs::remove_file(self.past[i].path()) {
                Ok(()) => {
                    let item = self.past.remove(i);
                    if item.id == self.note.id {
                        self.note = Note::default();
                        self.view.clear();
                        self.held = false
                    }
                    self.deleting = None
                }
                Err(e) => self.msg = e.to_string(),
            }
        }
    }
    fn settings(&mut self, ui: &mut Ui) {
        self.meter.read();
        ui.ctx().request_repaint_after(Duration::from_secs(1));
        ScrollArea::vertical().show(ui, |ui| {
            ui.heading("Speech recognition");
            ui.add_enabled_ui(self.job.is_none(), |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (i, m) in MODES.iter().enumerate() {
                        ui.selectable_value(&mut self.p.mode, i, *m);
                    }
                });
                ui.checkbox(
                    &mut self.p.clean,
                    "Remove “um” and “uh” from new transcripts",
                );
            });
            let actual = self.mode();
            self.mode_details(ui, actual);
            if self.job.is_some() {
                ui.label("Stop transcription to change these settings.");
            }
            ui.add_space(10.);
            ui.heading("Resource monitor");
            ui.label(format!(
                "CPU  {:.1}%     •     Memory  {} MB     •     Audio queue  {} ms",
                self.meter.cpu, self.meter.mb, self.lag
            ));
            ui.label(format!(
                "CPU   /   Up to {} recognition threads",
                self.p.threads()
            ));
            ui.add_space(10.);
            ui.heading("Appearance");
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.p.dark, "Dark theme");
                ui.checkbox(&mut self.p.pin, "Always on top");
            });
            ui.add(
                Slider::new(&mut self.p.size, 14.0..=40.)
                    .text("Transcript size")
                    .integer(),
            );
            let mut val = (self.p.alpha as f32 / 2.55).round();
            if ui
                .add(
                    Slider::new(&mut val, 40.0..=100.)
                        .integer()
                        .text("Opacity")
                        .suffix("%"),
                )
                .changed()
            {
                self.p.alpha = (val * 2.55).round() as u8;
            }
            ui.add_space(10.);
            ui.heading("Global shortcuts");
            ui.label("Choose the last key for Ctrl + Shift. Select Off to release a shortcut.");
            for (i, n) in [
                "Start / pause / resume",
                "Compact mode",
                "Always on top",
                "Click-through in compact mode",
            ]
            .iter()
            .enumerate()
            {
                ui.horizontal(|ui| {
                    ComboBox::from_id_salt(i)
                        .width(85.)
                        .selected_text(keyname(self.p.keys[i]))
                        .show_ui(ui, |ui| {
                            for k in [0, 32].into_iter().chain(b'A'..=b'Z') {
                                ui.selectable_value(&mut self.p.keys[i], k, keyname(k));
                            }
                        });
                    ui.label(*n);
                });
            }
            if !self.hot {
                ui.label("A shortcut is unavailable. Choose a different key or Off.");
            }
            ui.add_space(12.);
            ui.separator();
            ui.heading("About ineedtexts");
            ui.horizontal(|ui| {
                ui.label("Version 1.0.0   •   Created by");
                credit(ui);
            });
            ui.label("Speech stays on this PC. Text and settings are saved alongside the app.");
            ui.label("MIT • See the licenses folder for open-source notices.");
        });
    }
    fn setup(&mut self, ui: &mut Ui) {
        ui.heading("English model missing or damaged");
        ui.label("Run ineedtexts setup again or extract the full portable ZIP. Your saved transcripts will stay in place.");
    }
    fn mode(&self) -> usize {
        if self.job.is_some() {
            self.active_mode
        } else {
            self.p.effective()
        }
    }
}
impl App {
    fn update_preferences(&mut self, c: &Context, prev: Prefs) {
        if self.p != prev {
            if self.p.pin != prev.pin {
                set_pin(c, self.p.pin)
            }
            if self.p.alpha != prev.alpha {
                self.win.opacity(self.p.alpha)
            }
            if self.p.keys != prev.keys {
                self.hot = self.win.keys(&self.p.keys)
            }
            if let Err(e) = write("preferences.json", &self.p) {
                self.msg = e
            }
        }
    }
    fn show_main(&mut self, c: &Context) {
        if self.pass {
            self.pass = false;
            c.send_viewport_cmd(ViewportCommand::MousePassthrough(false))
        }
        self.hidden = false;
        self.win.restore()
    }
    fn sync_tray(&mut self) {
        use win::Status::*;
        let status = if self.closing {
            Finishing
        } else if self.job.is_none() {
            Ready
        } else if self.state() == audio::STOP {
            Finishing
        } else if self.state() == audio::PAUSE {
            Paused
        } else if !self.listening {
            Loading
        } else {
            Live
        };
        let tray = win::TrayState {
            status,
            pin: self.p.pin,
            compact: self.compact,
            can_start: self.ready
                && self.editor.is_none()
                && !(self.mode() == 3 && self.need_model),
            closing: self.closing,
        };
        if !self.win.sync(tray) && self.hidden {
            self.hidden = false;
            self.win.restore();
            self.msg = "The tray icon was unavailable. The window has been restored.".into()
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, c: &Context, _: &mut eframe::Frame) {
        self.poll(c);
        let prev = self.p.clone();
        let closing_request = c.input(|i| i.viewport().close_requested());
        let mut exit = closing_request;
        while let Some(action) = win::action() {
            use win::Action::*;
            match action {
                Restart => self.win.restart(),
                Open => self.show_main(c),
                Exit => exit = true,
                _ if self.closing => (),
                Toggle => {
                    self.toggle(c);
                    if self.hidden && !self.msg.is_empty() {
                        self.show_main(c)
                    }
                }
                Compact => {
                    self.compact(c);
                    if self.hidden {
                        self.show_main(c)
                    }
                }
                Pin => self.p.pin = !self.p.pin,
                Pass => self.passthrough(c),
                Stop => self.stop(),
                Settings => {
                    self.show_main(c);
                    if self.compact {
                        self.compact(c)
                    }
                    self.tab = 2;
                }
            }
        }
        if exit {
            self.commit_edit();
            self.closing = true;
            if let Some(dl) = &self.dl {
                let _ = dl
                    .control
                    .compare_exchange(0, models::PAUSE, Relaxed, Relaxed);
            }
            self.stop();
        }
        if self.closing {
            if self.dl.is_none() && self.job.is_none() {
                match self.note.save() {
                    Ok(()) => {
                        if !closing_request {
                            c.send_viewport_cmd(ViewportCommand::Close)
                        }
                        return;
                    }
                    Err(e) => {
                        self.msg = e;
                        self.closing = false;
                        self.show_main(c)
                    }
                }
            }
            if closing_request {
                c.send_viewport_cmd(ViewportCommand::CancelClose)
            }
        }
        if self.hidden {
            self.update_preferences(c, prev);
            self.sync_tray();
            return;
        }
        if self.tab == 0 && c.input(|i| i.modifiers.ctrl && i.key_pressed(Key::F)) {
            self.find = true;
            self.search_focus = true
        }
        if c.input(|i| i.key_pressed(Key::Escape)) {
            self.find = false
        }
        let mut vis = if self.p.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        vis.panel_fill = if self.p.dark {
            Color32::from_rgb(19, 24, 31)
        } else {
            Color32::from_rgb(242, 246, 248)
        };
        vis.widgets.noninteractive.fg_stroke.color = if self.p.dark {
            Color32::from_rgb(222, 231, 239)
        } else {
            INK
        };
        vis.hyperlink_color = if self.p.dark { GREEN } else { INK };
        vis.selection.bg_fill = Color32::from_rgb(25, 114, 98);
        vis.widgets.inactive.corner_radius = CornerRadius::same(7);
        vis.widgets.inactive.bg_fill = if self.p.dark {
            Color32::from_rgb(40, 49, 60)
        } else {
            Color32::from_rgb(221, 231, 236)
        };
        c.set_visuals(vis);
        CentralPanel::default()
            .frame(
                Frame::central_panel(&c.style()).inner_margin(if self.compact { 10 } else { 20 }),
            )
            .show(c, |ui| {
                ui.spacing_mut().button_padding = vec2(12., 7.);
                ui.spacing_mut().item_spacing = vec2(8., 7.);
                if !self.compact {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("ineedtexts").size(24.).strong());
                        ui.add_space(4.);
                        for (i, t) in ["Live", "History", "Settings"].iter().enumerate() {
                            if ui.selectable_label(i == self.tab, *t).clicked() {
                                self.tab = i;
                                if i == 1 {
                                    self.past = history();
                                    self.deleting = None
                                }
                            }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Hide to tray").clicked() {
                                self.hidden = self.win.hide();
                                if !self.hidden {
                                    self.msg = "Windows could not create a tray icon".into()
                                }
                            }
                            if ui.button("Compact").clicked() {
                                self.compact(c)
                            }
                        });
                    });
                    ui.add_space(4.);
                    ui.separator();
                }
                if !self.msg.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Dismiss").clicked() {
                            self.msg.clear()
                        }
                        ui.colored_label(
                            if self.p.dark {
                                Color32::LIGHT_RED
                            } else {
                                Color32::DARK_RED
                            },
                            &self.msg,
                        );
                    });
                }
                if !self.ready {
                    self.setup(ui);
                    return;
                }
                if self.tab == 0 {
                    ui.horizontal(|ui| {
                        let status = if self.pass {
                            "Click-through"
                        } else if self.job.is_none() {
                            "Ready"
                        } else if self.state() == audio::PAUSE {
                            "Paused"
                        } else if !self.listening {
                            "Loading…"
                        } else {
                            "Live"
                        };
                        let (dot, _) = ui.allocate_exact_size(vec2(10., 10.), Sense::hover());
                        ui.painter().circle_filled(dot.center(), 4., accent(ui));
                        ui.label(RichText::new(status).strong().color(accent(ui)));
                        if self.pass {
                            ui.label(format!("Ctrl+Shift+{} to unlock", keyname(self.p.keys[3])));
                        } else if self.job.is_some() {
                            ui.add(
                                ProgressBar::new((self.level * 6.).min(1.))
                                    .desired_width(75.)
                                    .desired_height(5.)
                                    .fill(accent(ui)),
                            );
                        }
                        if self.compact && !self.pass && self.mode() == 3 {
                            ui.label(RichText::new("Ultra").color(accent(ui)));
                        }
                        if !self.compact {
                            ui.label(
                                RichText::new(format!(
                                    "English    /    {}    /    Mic off",
                                    match self.mode() {
                                        1 => "Low-end",
                                        2 => "Balanced",
                                        _ => "Ultra · Parakeet v2",
                                    }
                                ))
                                .color(muted(ui)),
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            credit(ui);
                            if !self.compact {
                                ui.label(RichText::new("by").color(muted(ui)));
                            }
                        });
                    });
                    self.live(ui)
                } else if self.tab == 1 {
                    self.archive(ui)
                } else {
                    self.settings(ui)
                }
            });
        self.update_preferences(c, prev);
        self.sync_tray();
    }
}
impl App {
    fn mode_details(&mut self, ui: &mut Ui, actual: usize) {
        let (name, description) = match actual {
            1 => (
                "Low-end",
                "Uses one CPU thread. Reviews recent speech about every 1.4 seconds.",
            ),
            2 => (
                "Balanced",
                "Compares four possible word sequences and keeps more context across brief pauses.",
            ),
            _ => (
                "Ultra",
                "Compares four draft readings, then checks the audio again with Parakeet v2.",
            ),
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(name).strong().color(accent(ui)));
            ui.label(description);
        });
        ui.add_space(6.);
        ui.heading("Speech models");
        let bg = if self.p.dark {
            Color32::from_rgb(30, 37, 46)
        } else {
            Color32::WHITE
        };
        Frame::new()
            .inner_margin(14)
            .corner_radius(10)
            .fill(bg)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.strong("English • Low-end and Balanced");
                    ui.label(RichText::new("Installed   /   136 MB").color(accent(ui)));
                });
                ui.label(
                    RichText::new("Parakeet 110M   ·   Included with ineedtexts").color(muted(ui)),
                );
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.strong("Ultra • Parakeet v2");
                    if !self.need_model {
                        ui.label(RichText::new("Installed   /   661 MB").color(accent(ui)));
                    } else {
                        ui.label(RichText::new("Optional   /   482 MB download").color(muted(ui)));
                    }
                });
                if let Some(dl) = &self.dl {
                    let phase = dl.control.load(Relaxed);
                    let bytes = models::bytes();
                    let text = match phase {
                        models::CHECK => "Verifying download…".into(),
                        models::UNPACK => "Installing and checking files…".into(),
                        models::PAUSE => "Pausing…".into(),
                        models::CANCEL => "Canceling…".into(),
                        _ => format!("{:.1} MB of 482.4 MB", bytes as f64 / 1e6),
                    };
                    ui.add(
                        ProgressBar::new(bytes as f32 / models::SIZE as f32)
                            .fill(accent(ui))
                            .desired_height(6.),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.label(text);
                        if phase == 0 {
                            for (label, action) in
                                [("Pause", models::PAUSE), ("Cancel", models::CANCEL)]
                            {
                                if ui.button(label).clicked() {
                                    let _ =
                                        dl.control.compare_exchange(0, action, Relaxed, Relaxed);
                                }
                            }
                        }
                    });
                } else if self.need_model {
                    let bytes = models::bytes();
                    ui.label(
                        RichText::new("Needs 1.2 GB free during setup. Works offline afterward.")
                            .color(muted(ui)),
                    );
                    ui.horizontal_wrapped(|ui| {
                        let label = if bytes == models::SIZE {
                            "Finish installation"
                        } else if bytes > 0 {
                            "Resume download"
                        } else {
                            "Download Ultra"
                        };
                        if primary(ui, label) {
                            self.dl = Some(models::start());
                            self.msg.clear();
                        }
                        if bytes > 0 {
                            ui.label(format!("{:.1} MB saved", bytes as f64 / 1e6));
                            if ui.button("Discard").clicked() {
                                if let Err(e) = models::discard() {
                                    self.msg = e.to_string()
                                }
                            }
                        }
                    });
                } else if self.job.is_some() {
                    ui.label("Stop transcription before removing Ultra.");
                } else if self.confirm_remove {
                    ui.label("Remove the Ultra model? Your transcripts will stay.");
                    ui.horizontal(|ui| {
                        if ui.button("Keep Ultra").clicked() {
                            self.confirm_remove = false
                        }
                        if ui.button("Remove 661 MB").clicked() {
                            self.confirm_remove = false;
                            match models::remove() {
                                Ok(()) => {
                                    self.need_model = true;
                                    if self.p.mode == 3 {
                                        self.p.mode = 2
                                    }
                                }
                                Err(e) => {
                                    self.need_model = !engine::large_present();
                                    self.msg = e.to_string()
                                }
                            }
                        }
                    });
                } else if ui.button("Remove Ultra").clicked() {
                    self.confirm_remove = true
                }
            });
    }
}
