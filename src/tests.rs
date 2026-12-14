use super::*;
#[test]
fn edited_text_keeps_live_tail() {
    let mut note = Note::new();
    note.append("Earlier.");
    let len = note.text.len();
    note.append("Just now.");
    note.replace_prefix(len, "Corrected.".into());
    assert_eq!(note.text, "Corrected. Just now.");
}
#[test]
fn profile() {
    assert_eq!(CREDIT, "https://github.com/kauie")
}
#[test]
fn portable_history() {
    let mut note = Note::new();
    note.id.push_str("-test");
    note.append("An English class.");
    note.save().unwrap();
    note.append("Next.");
    note.save().unwrap();
    let loaded = history().into_iter().find(|s| s.id == note.id).unwrap();
    assert_eq!(note.text, loaded.text);
    fs::remove_file(note.path()).unwrap()
}
#[test]
#[ignore]
fn loopback() {
    #[link(name = "winmm")]
    extern "system" {
        fn PlaySoundW(sound: *const u16, module: isize, flags: u32) -> i32;
    }
    let input = fs::read(std::env::var_os("TEST_WAV").unwrap()).unwrap();
    let mut wav = input.clone();
    for chunk in wav[44..].chunks_exact_mut(2) {
        let x = i16::from_le_bytes([chunk[0], chunk[1]]) / 128;
        chunk.copy_from_slice(&x.to_le_bytes())
    }
    std::env::set_current_dir("../ineedtexts").unwrap();
    let j = audio::start(
        3,
        audio::Source::App(std::process::id()),
        2,
        false,
        Context::default(),
    );
    match j.rx.recv_timeout(Duration::from_secs(20)).unwrap() {
        audio::Event::Live => (),
        audio::Event::Error(e) => panic!("{e}"),
        _ => panic!("Startup failed"),
    }
    assert_ne!(unsafe { PlaySoundW(wav.as_ptr().cast(), 0, 4 | 2) }, 0);
    std::thread::sleep(Duration::from_millis(500));
    j.state.store(audio::STOP, Relaxed);
    let mut result = String::new();
    let mut updates = 0;
    let mut finals = 0;
    loop {
        match j.rx.recv_timeout(Duration::from_secs(6)).unwrap() {
            audio::Event::Text(t, done) => {
                println!("{t}");
                updates += 1;
                if done {
                    finals += 1;
                    result.push_str(&t)
                }
            }
            audio::Event::Error(e) => panic!("{e}"),
            audio::Event::End => break,
            _ => (),
        }
    }
    assert!(
        finals == 1
            && updates > 2
            && result.contains("yellow lamps")
            && result.to_lowercase().contains("quarter"),
        "{updates} updates {result}"
    );
}
#[test]
fn credit_opens_exact_profile() {
    let ctx = Context::default();
    let mut pos = Pos2::ZERO;
    let mut frame = |events: Vec<Event>| {
        ctx.run(
            RawInput {
                events,
                ..Default::default()
            },
            |c| {
                CentralPanel::default().show(c, |ui| {
                    pos = credit(ui).rect.center();
                });
            },
        )
        .platform_output
        .commands
    };
    let _ = frame(vec![]);
    drop(frame);
    let click = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    for down in [true, false] {
        let out = ctx.run(
            RawInput {
                events: vec![Event::PointerMoved(pos), click(down)],
                ..Default::default()
            },
            |c| {
                CentralPanel::default().show(c, |ui| {
                    credit(ui);
                });
            },
        );
        if !down {
            assert!(out.platform_output.commands.iter().any(
                |c| matches!(c,OutputCommand::OpenUrl(u) if u.url=="https://github.com/kauie")
            ))
        }
    }
}
#[test]
fn selection_survives_live_updates() {
    let mut view = "First lesson".to_string();
    refresh_view(&mut view, "First lesson.", "More speech", true);
    assert_eq!(view, "First lesson. More speech");
    refresh_view(&mut view, "First lesson.", "Corrected speech", true);
    assert_eq!(view, "First lesson. More speech");
    refresh_view(&mut view, "First lesson.", "Corrected speech", false);
    assert_eq!(view, "First lesson. Corrected speech");
}
#[test]
fn copy_only_original_range() {
    let ctx = Context::default();
    let id = Id::new("copy-check");
    let draw = |mut text: &str, first: bool, events| {
        ctx.run(
            RawInput {
                events,
                ..Default::default()
            },
            |c| {
                CentralPanel::default().show(c, |ui| {
                    let mut output = TextEdit::multiline(&mut text).id(id).show(ui);
                    if first {
                        output
                            .state
                            .cursor
                            .set_char_range(Some(egui_range(0, text.chars().count())));
                        output.state.store(c, id);
                        output.response.request_focus()
                    }
                });
            },
        )
    };
    let _ = draw("Original words", true, vec![]);
    let result = draw("Original words and live speech", false, vec![Event::Copy]);
    assert!(result
        .platform_output
        .commands
        .iter()
        .any(|c| matches!(c,OutputCommand::CopyText(t) if t=="Original words")));
}
fn words(s: &str) -> Vec<String> {
    s.split_whitespace()
        .map(|w| {
            w.chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect::<String>()
                .to_ascii_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}
fn errors(a: &[String], b: &[String]) -> usize {
    let mut row: Vec<_> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut diag = i;
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let next = (diag + usize::from(x != y))
                .min(row[j] + 1)
                .min(row[j + 1] + 1);
            diag = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}
#[test]
#[ignore]
fn accents() {
    let root = std::path::PathBuf::from(std::env::var_os("SPEECH_TEST").unwrap());
    std::env::set_current_dir("../ineedtexts").unwrap();
    let threads: i32 = std::env::var("THREADS")
        .unwrap_or("4".into())
        .parse()
        .unwrap();
    for dir in std::env::var("MODELS").unwrap().split(';') {
        let mode = match dir {
            "Low-end" => 1,
            "Balanced" => 2,
            "Ultra" => 3,
            _ => panic!("Unknown mode"),
        };
        let mut runner =
            ultra::Recognizer::new(mode, threads.min([0, 1, 1, 4][mode]), false).unwrap();
        let (mut total, mut edits, mut seconds) = (0, 0, 0.);
        let now = Instant::now();
        for f in fs::read_dir(&root).unwrap().flatten() {
            let path = f.path();
            if !path.extension().is_some_and(|v| v == "wav") {
                continue;
            }
            let wav: Vec<f32> = hound::WavReader::open(&path)
                .unwrap()
                .samples::<i16>()
                .map(|x| x.unwrap() as f32 / 32768.)
                .collect();
            let reference = words(&fs::read_to_string(path.with_extension("txt")).unwrap());
            let mut result = String::new();
            seconds += wav.len() as f32 / 16000.;
            let mut out = |t: String, done: bool| {
                if done {
                    result.push_str(&t);
                    result.push(' ')
                }
            };
            for chunk in wav.chunks(320) {
                runner.push(chunk, &mut out).unwrap()
            }
            runner.finish(&mut out).unwrap();
            let count = errors(&reference, &words(&result));
            total += reference.len();
            edits += count;
            println!(
                "{} {count} {result}",
                path.file_stem().unwrap().to_string_lossy()
            );
        }
        println!(
            "SCORE {dir} {edits}/{total} WER {:.2}% {seconds}s audio in {:?}",
            edits as f64 * 100. / total as f64,
            now.elapsed()
        );
    }
}
#[test]
#[ignore]
fn paced() {
    let root = std::path::PathBuf::from(std::env::var_os("SPEECH_TEST").unwrap());
    std::env::set_current_dir("../ineedtexts").unwrap();
    let mode: usize = std::env::var("MODE").unwrap().parse().unwrap();
    let mut runner = ultra::Recognizer::new(mode, [0, 1, 1, 4][mode], false).unwrap();
    let path = root.join("0.wav");
    let samples: Vec<f32> = hound::WavReader::open(&path)
        .unwrap()
        .samples::<i16>()
        .map(|x| x.unwrap() as f32 / 32768.)
        .collect();
    let mut m = win::Meter::default();
    m.read();
    let mut peak = 0;
    let mut sum = 0.;
    let mut count = 0;
    let start = Instant::now();
    let mut first = None;
    let mut n = 0;
    let mut text = String::new();
    let mut report = |t: String, end: bool| {
        if end {
            text.push_str(&t);
            text.push(' ')
        } else if !t.is_empty() {
            n += 1;
            first.get_or_insert(start.elapsed());
        }
    };
    for (i, chunk) in samples.chunks(320).enumerate() {
        let due = Duration::from_millis((i as u64 + 1) * 20);
        std::thread::sleep(due.saturating_sub(start.elapsed()));
        runner.push(chunk, &mut report).unwrap();
        if i % 50 == 49 {
            m.read();
            peak = peak.max(m.mb);
            sum += m.cpu;
            count += 1;
        }
    }
    runner.finish(&mut report).unwrap();
    println!("mode {mode}, first {first:?}, {n} drafts, peak {peak} MiB working set, average CPU {:.1}%, final {text}",sum/count as f64);
    assert!(n > 3 && !text.is_empty())
}
#[test]
fn choose_installed_mode() {
    assert_eq!(automatic(2, true), 1);
    assert_eq!(automatic(6, false), 2);
    assert_eq!(automatic(12, false), 2);
    assert_eq!(automatic(12, true), 3)
}
#[test]
#[ignore]
fn offline_base() {
    let root = std::path::PathBuf::from(std::env::var_os("APP_TEST").unwrap());
    std::env::set_current_dir(root).unwrap();
    assert!(engine::ready());
    assert!(!engine::large_present());
    let mut r = ultra::Recognizer::new(1, 1, false).unwrap();
    let mut count = 0;
    let mut emit = |_: String, _: bool| count += 1;
    for _ in 0..3600 {
        r.push(&[0.; 16000], &mut emit).unwrap()
    }
    r.finish(&mut emit).unwrap();
    assert_eq!(count, 0);
}
#[test]
#[ignore]
fn quiet_followup() {
    let root = std::path::PathBuf::from(std::env::var_os("SPEECH_TEST").unwrap());
    std::env::set_current_dir("../ineedtexts").unwrap();
    let read = |name: &str| {
        hound::WavReader::open(root.join(name))
            .unwrap()
            .samples::<i16>()
            .map(|s| s.unwrap() as f32 / 32768.)
            .collect::<Vec<_>>()
    };
    let mut audio = read("0.wav");
    audio.extend([0.; 16000]);
    let quiet = read("15.wav");
    audio.extend(quiet[quiet.len() - 17600..].iter().map(|x| x * 0.025));
    let mut r = ultra::Recognizer::new(3, 4, false).unwrap();
    let mut transcript = String::new();
    let mut report = |t: String, end: bool| {
        if end {
            transcript.push_str(&t);
            transcript.push(' ')
        }
    };
    for chunk in audio.chunks(320) {
        r.push(chunk, &mut report).unwrap()
    }
    r.finish(&mut report).unwrap();
    println!("{transcript}");
    assert!(transcript.to_ascii_lowercase().contains("escape"))
}
