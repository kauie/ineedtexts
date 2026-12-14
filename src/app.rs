struct App {
    win: win::Window,
    p: Prefs,
    tab: usize,
    compact: bool,
    pass: bool,
    hot: bool,
    hidden: bool,
    ready: bool,
    need_model: bool,
    dl: Option<models::Transfer>,
    confirm_remove: bool,
    active_mode: usize,
    msg: String,
    src: usize,
    sources: Vec<(audio::Source, String)>,
    job: Option<audio::Job>,
    listening: bool,
    closing: bool,
    level: f32,
    lag: u64,
    meter: win::Meter,
    note: Note,
    partial: String,
    view: String,
    scrolled: bool,
    held: bool,
    jump: bool,
    editor: Option<(String, usize)>,
    past: Vec<Note>,
    opened: Option<Note>,
    deleting: Option<usize>,
    filter: String,
    find: bool,
    query: String,
    search_pos: usize,
    search_focus: bool,
}
fn muted(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(171, 187, 202)
    } else {
        Color32::from_rgb(74, 87, 101)
    }
}
fn accent(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        GREEN
    } else {
        Color32::from_rgb(0, 112, 88)
    }
}
fn primary(ui: &mut Ui, label: &str) -> bool {
    ui.add(
        Button::new(RichText::new(label).strong().color(INK))
            .fill(GREEN)
            .min_size(vec2(100., 34.)),
    )
    .clicked()
}
fn credit(ui: &mut Ui) -> Response {
    ui.hyperlink_to(RichText::new("@kauie").color(accent(ui)).strong(), CREDIT)
        .on_hover_text(CREDIT)
}
fn set_pin(ctx: &Context, on: bool) {
    ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if on {
        WindowLevel::AlwaysOnTop
    } else {
        WindowLevel::Normal
    }))
}
fn keyname(k: u8) -> String {
    match k {
        0 => "Off".into(),
        32 => "Space".into(),
        v => (v as char).to_string(),
    }
}
impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        let _ = wasapi::initialize_sta();
        let ctx = &cc.egui_ctx;
        ctx.style_mut(|s| {
            for style in [TextStyle::Body, TextStyle::Button] {
                s.text_styles.insert(style, FontId::proportional(15.));
            }
        });
        let hwnd = match cc.window_handle().unwrap().as_raw() {
            RawWindowHandle::Win32(h) => h.hwnd.get() as _,
            _ => unreachable!(),
        };
        let win = win::Window::new(hwnd, ctx.clone());
        let mut p: Prefs = fs::read("preferences.json")
            .ok()
            .and_then(|s| serde_json::from_slice(&s).ok())
            .unwrap_or_default();
        p.mode = p.mode.min(3);
        p.alpha = p.alpha.max(95);
        p.size = p.size.clamp(14., 40.);
        let hot = win.keys(&p.keys);
        set_pin(ctx, p.pin);
        if p.alpha < 255 {
            win.opacity(p.alpha)
        }
        Self {
            win,
            p,
            hot,
            tab: 0,
            compact: false,
            pass: false,
            hidden: false,
            ready: engine::ready(),
            need_model: !engine::large_present(),
            dl: None,
            confirm_remove: false,
            active_mode: 0,
            msg: if hot {
                String::new()
            } else {
                "Some shortcuts are in use. Change them in Settings.".into()
            },
            src: 0,
            sources: audio::sources(),
            job: None,
            listening: false,
            closing: false,
            level: 0.,
            lag: 0,
            meter: Default::default(),
            note: Default::default(),
            partial: String::new(),
            view: String::new(),
            scrolled: false,
            held: false,
            jump: false,
            editor: None,
            past: vec![],
            opened: None,
            deleting: None,
            filter: String::new(),
            find: false,
            query: String::new(),
            search_pos: 0,
            search_focus: false,
        }
    }
    fn state(&self) -> u8 {
        self.job
            .as_ref()
            .map_or(audio::STOP, |j| j.state.load(Relaxed))
    }
    fn toggle(&mut self, c: &Context) {
        if self.closing {
            return;
        }
        if let Some(j) = &self.job {
            if self.state() != audio::STOP {
                j.state.store(
                    if self.state() == audio::RUN {
                        audio::PAUSE
                    } else {
                        audio::RUN
                    },
                    Relaxed,
                );
                self.level = 0.
            }
        } else if self.ready && self.editor.is_none() {
            if self.p.effective() == 3 && (self.need_model || self.dl.is_some()) {
                self.tab = 2;
                if self.compact {
                    self.compact(c);
                    self.tab = 2;
                }
                self.msg = "Open Settings to download the Ultra model or select Balanced.".into();
                return;
            }
            if let Err(e) = self.note.save() {
                self.msg = e;
                return;
            }
            self.note = Note::new();
            if let Err(e) = self.note.save() {
                self.msg = e;
                return;
            }
            self.tab = 0;
            self.scrolled = false;
            self.view.clear();
            self.partial.clear();
            self.held = false;
            self.jump = true;
            self.msg.clear();
            self.listening = false;
            self.active_mode = self.p.effective();
            self.job = Some(audio::start(
                self.active_mode,
                self.sources[self.src].0.clone(),
                self.p.threads(),
                self.p.clean,
                c.clone(),
            ));
        }
    }
    fn stop(&self) {
        if let Some(j) = &self.job {
            j.state.store(audio::STOP, Relaxed)
        }
    }
    fn save(&mut self) {
        if let Err(e) = self.note.save() {
            self.msg = e
        }
    }
    fn commit_edit(&mut self) {
        if let Some((t, len)) = self.editor.take() {
            self.note.replace_prefix(len, t);
            self.save();
            self.held = false;
            self.refresh()
        }
    }
    fn refresh(&mut self) {
        refresh_view(&mut self.view, &self.note.text, &self.partial, self.held)
    }
    fn poll(&mut self, c: &Context) {
        if let Some(r) = &self.dl {
            let done = match r.result.try_recv() {
                Ok(v) => Some(v),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("Download worker stopped. Please retry.".into()))
                }
                _ => None,
            };
            if let Some(result) = done {
                self.dl = None;
                match result {
                    Ok(true) => {
                        self.need_model = false;
                        self.msg.clear();
                    }
                    Ok(false) => self.msg.clear(),
                    Err(e) => self.msg = e,
                }
            }
        }
        if let Some(j) = &self.job {
            let events: Vec<_> = j.rx.try_iter().collect();
            for ev in events {
                match ev {
                    audio::Event::Live => self.listening = true,
                    audio::Event::Level(v, lag) => {
                        self.level = v;
                        self.lag = lag
                    }
                    audio::Event::Error(e) => {
                        if e.starts_with("Ultra needs") {
                            self.need_model = true
                        }
                        self.msg = e
                    }
                    audio::Event::Text(t, end) => {
                        if end {
                            self.note.append(&t);
                            self.partial.clear();
                            self.save()
                        } else {
                            self.partial = t
                        }
                        self.refresh()
                    }
                    audio::Event::End => {
                        self.job = None;
                        self.level = 0.;
                        self.listening = false;
                        if !self.partial.is_empty() {
                            self.note.append(&self.partial);
                            self.partial.clear();
                            self.save()
                        }
                        self.refresh();
                        if self.hidden && !self.msg.is_empty() {
                            self.show_main(c);
                        }
                    }
                }
            }
        }
        if self.job.is_some() || self.dl.is_some() {
            c.request_repaint_after(Duration::from_millis(if self.hidden { 500 } else { 140 }))
        }
    }
    fn compact(&mut self, c: &Context) {
        self.compact = !self.compact;
        self.tab = 0;
        self.pass = false;
        c.send_viewport_cmd(ViewportCommand::MousePassthrough(false));
        c.send_viewport_cmd(ViewportCommand::MinInnerSize(if self.compact {
            vec2(440., 185.)
        } else {
            vec2(660., 440.)
        }));
        c.send_viewport_cmd(ViewportCommand::InnerSize(if self.compact {
            vec2(520., 270.)
        } else {
            vec2(880., 620.)
        }));
    }
    fn passthrough(&mut self, c: &Context) {
        if self.compact && self.hot && self.p.keys[3] != 0 {
            self.pass = !self.pass;
            c.send_viewport_cmd(ViewportCommand::MousePassthrough(self.pass));
        }
    }
    fn controls(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let s = self.state();
        ui.horizontal_wrapped(|ui| {
            if self.job.is_none() {
                if ui
                    .add_enabled_ui(self.editor.is_none(), |ui| primary(ui, "Start live"))
                    .inner
                {
                    self.toggle(&ctx)
                }
            } else if s == audio::STOP {
                ui.label("Finishing…");
            } else {
                if ui
                    .button(if s == audio::RUN { "Pause" } else { "Resume" })
                    .clicked()
                {
                    self.toggle(&ctx)
                }
                if ui.button("Stop").clicked() {
                    self.stop()
                }
            }
            if self.editor.is_some() {
                if ui.button("Done").clicked() {
                    self.commit_edit()
                }
            } else if ui
                .add_enabled(!self.note.text.is_empty(), Button::new("Edit"))
                .on_hover_text("Edit finished sentences while transcription continues")
                .clicked()
            {
                self.editor = Some((self.note.text.clone(), self.note.text.len()));
                self.held = false
            }
            if self.held || self.scrolled {
                if ui.button("↓ Jump to live").clicked() {
                    self.held = false;
                    self.jump = true;
                    self.refresh();
                    ui.memory_mut(|m| m.surrender_focus(Id::new("speech")));
                }
            }
            if self.compact {
                if ui.button("Expand").clicked() {
                    self.compact(&ctx)
                }
                if self.hot
                    && self.p.keys[3] != 0
                    && ui
                        .button("Click-through")
                        .on_hover_text(format!(
                            "Restore with Ctrl+Shift+{}",
                            keyname(self.p.keys[3])
                        ))
                        .clicked()
                {
                    self.passthrough(&ctx)
                }
            }
        });
    }
    fn live(&mut self, ui: &mut Ui) {
        if !self.compact {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Audio source").color(muted(ui)));
                ui.add_enabled_ui(self.job.is_none(), |ui| {
                    ComboBox::from_id_salt("src")
                        .width(320.)
                        .selected_text(&self.sources[self.src].1)
                        .show_ui(ui, |ui| {
                            for (i, (_, n)) in self.sources.iter().enumerate() {
                                ui.selectable_value(&mut self.src, i, n);
                            }
                        });
                    if ui.button("Refresh").clicked() {
                        self.sources = audio::sources();
                        self.src = 0
                    }
                });
            });
            ui.add_space(10.);
        }
        self.controls(ui);
        let mut match_at = None;
        if self.find {
            ui.horizontal(|ui| {
                let r =
                    ui.add(TextEdit::singleline(&mut self.query).hint_text("Find in transcript"));
                if self.search_focus {
                    r.request_focus();
                    self.search_focus = false
                }
                if !self.query.is_empty() {
                    let count = self
                        .view
                        .to_lowercase()
                        .matches(&self.query.to_lowercase())
                        .count();
                    ui.label(format!("{count} matches"));
                    if count > 0
                        && (ui.button("Find next").clicked()
                            || ui.input(|i| i.key_pressed(Key::Enter)))
                    {
                        let q = self.query.to_ascii_lowercase();
                        let lower = self.view.to_ascii_lowercase();
                        let from = self.search_pos.min(lower.len());
                        if let Some(p) = lower
                            .get(from..)
                            .and_then(|v| v.find(&q))
                            .map(|x| x + from)
                            .or_else(|| lower.find(&q))
                        {
                            self.search_pos = p + q.len();
                            match_at = Some((
                                lower[..p].chars().count(),
                                lower[..self.search_pos].chars().count(),
                            ))
                        }
                    }
                }
                if ui.button("Close").clicked() {
                    self.find = false
                }
            });
        }
        ui.add_space(6.);
        let bg = if self.p.dark {
            Color32::from_rgb(29, 35, 43)
        } else {
            Color32::WHITE
        };
        Frame::new()
            .fill(bg)
            .corner_radius(12)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                if let Some((edit, base)) = &mut self.editor {
                    ui.label("Editing earlier text • New speech continues below");
                    let h = ui.available_height() * 0.6;
                    ScrollArea::vertical()
                        .id_salt("edit")
                        .max_height(h)
                        .show(ui, |ui| {
                            ui.add(
                                TextEdit::multiline(edit)
                                    .desired_width(f32::INFINITY)
                                    .font(FontId::proportional(self.p.size)),
                            );
                        });
                    ui.separator();
                    ScrollArea::vertical()
                        .id_salt("tail")
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            ui.label(format!("{} {}", &self.note.text[*base..], self.partial));
                        });
                    return;
                }
                if self.view.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space((ui.available_height() * 0.40 - 42.).max(0.));
                        if !self.compact {
                            let (r, _) = ui.allocate_exact_size(vec2(80., 46.), Sense::hover());
                            for (i, h) in
                                [5., 11., 16., 9., 20., 13., 6., 9., 4.].iter().enumerate()
                            {
                                let a = r.center() + vec2(i as f32 * 8. - 32., 0.);
                                ui.painter().line_segment(
                                    [a - vec2(0., *h), a + vec2(0., *h)],
                                    Stroke::new(4_f32, accent(ui)),
                                );
                            }
                            ui.add_space(4.);
                        }
                        ui.label(
                            RichText::new(if self.job.is_none() {
                                "Ready for class"
                            } else {
                                "Listening for speech…"
                            })
                            .size(23.)
                            .strong(),
                        );
                        ui.add_space(5.);
                        ui.label(
                            RichText::new(if self.job.is_none() {
                                "Choose an audio source and press Start live."
                            } else {
                                "Check the audio source if the meter stays still."
                            })
                            .color(muted(ui)),
                        );
                        if !self.compact {
                            ui.label(
                                RichText::new(
                                    "Only transcribe classes you have permission to capture.",
                                )
                                .color(muted(ui)),
                            );
                        }
                    });
                    return;
                }
                let id = Id::new("speech");
                let select_all = ui.input(|i| i.modifiers.ctrl && i.key_pressed(Key::A))
                    && (!self.find || ui.memory(|m| m.has_focus(id)));
                let jump = std::mem::take(&mut self.jump);
                let mut area = ScrollArea::vertical()
                    .id_salt("live")
                    .drag_to_scroll(false)
                    .stick_to_bottom(!self.held);
                if jump {
                    area = area.vertical_scroll_offset(1e8);
                }
                if select_all {
                    self.held = false;
                    self.refresh()
                }
                let res = area.show(ui, |ui| {
                    let mut text = self.view.as_str();
                    let mut out = TextEdit::multiline(&mut text)
                        .id(id)
                        .font(FontId::proportional(self.p.size))
                        .frame(false)
                        .desired_width(f32::INFINITY)
                        .show(ui);
                    out.state.clear_undoer();
                    if let Some((a, b)) = match_at {
                        let range = egui_range(a, b);
                        out.state.cursor.set_char_range(Some(range));
                        out.state.store(ui.ctx(), id);
                        out.response.request_focus();
                        let cursor = out.galley.from_ccursor(text::CCursor::new(a));
                        ui.scroll_to_rect(
                            out.galley
                                .pos_from_cursor(&cursor)
                                .translate(out.galley_pos.to_vec2()),
                            Some(Align::Center),
                        );
                        self.held = true;
                    } else if select_all || jump {
                        let end = text.chars().count();
                        let start = if select_all { 0 } else { end };
                        out.state
                            .cursor
                            .set_char_range(Some(egui_range(start, end)));
                        out.state.store(ui.ctx(), id);
                        if select_all {
                            out.response.request_focus();
                        }
                        self.held = select_all;
                    } else if out.response.has_focus() {
                        let held = out.cursor_range.is_some_and(|r| !r.is_empty())
                            || out.response.dragged();
                        if held != self.held {
                            self.held = held;
                            if !held {
                                self.refresh()
                            }
                        }
                    }
                });
                self.scrolled =
                    res.content_size.y - res.inner_rect.height() - res.state.offset.y > 4.;
            });
    }
}
fn egui_range(a: usize, b: usize) -> text::CCursorRange {
    text::CCursorRange::two(text::CCursor::new(a), text::CCursor::new(b))
}
fn refresh_view(view: &mut String, finalized: &str, partial: &str, held: bool) {
    let mut next = String::with_capacity(finalized.len() + partial.len() + 1);
    next.push_str(finalized);
    if !partial.is_empty() {
        if !next.is_empty() {
            next.push(' ')
        }
        next.push_str(partial)
    }
    if !held || next.starts_with(view.as_str()) {
        *view = next
    }
}
