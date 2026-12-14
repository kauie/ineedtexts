//! A bounded worker revisits the current phrase. Final requests are never dropped.
use crate::refine::Refiner;
use std::{collections::VecDeque, sync::mpsc::*, thread};
const RATE: usize = 16000;
struct Task {
    audio: Vec<f32>,
    id: u64,
    finalize: bool,
    verify_tail: bool,
}
struct Answer {
    id: u64,
    finalize: bool,
    text: String,
}
pub struct Recognizer {
    tx: SyncSender<Task>,
    rx: Receiver<Answer>,
    mode: usize,
    clean: bool,
    samples: Vec<f32>,
    quiet: usize,
    loud: usize,
    peak: f32,
    previous_peak: f32,
    id: u64,
    next: usize,
    pending: bool,
    draft: String,
    waiting: VecDeque<String>,
    last: String,
}
fn tidy(text: &str, clean: bool) -> String {
    if !clean {
        return text.trim().to_owned();
    }
    text.split_whitespace()
        .filter(|s| {
            !matches!(
                s.trim_matches(|c: char| !c.is_alphabetic())
                    .to_ascii_lowercase()
                    .as_str(),
                "uh" | "um" | "uhh" | "umm"
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl Recognizer {
    pub fn new(mode: usize, threads: i32, clean: bool) -> Result<Self, String> {
        let (tx, tasks) = sync_channel::<Task>(3);
        let (results, rx) = channel();
        let (init, ready) = sync_channel(1);
        thread::spawn(move || {
            let load = || -> Result<_, String> {
                let base = Refiner::new("english", 1, draft_paths(mode))?;
                let ultra = if mode == 3 {
                    if !crate::engine::parakeet_ready() {
                        return Err(
                            "Ultra needs repair. Open Settings to download it again.".into()
                        );
                    }
                    Some(Refiner::new("parakeet", threads, 1)?)
                } else {
                    None
                };
                Ok((base, ultra))
            };
            let (mut base, mut ultra) = match load() {
                Ok(v) => v,
                Err(e) => {
                    let _ = init.send(Err(e));
                    return;
                }
            };
            if init.send(Ok(())).is_err() {
                return;
            }
            for t in tasks {
                let model = if t.finalize {
                    ultra.as_mut().unwrap_or(&mut base)
                } else {
                    &mut base
                };
                let mut text = model.decode(&t.audio);
                // TDT sometimes turns room tone into a single word. Ask the compact
                // model before keeping such a word, without filtering by vocabulary.
                if t.verify_tail
                    && text.split_whitespace().count() == 1
                    && base.decode(&t.audio).trim().is_empty()
                {
                    text.clear()
                }
                if results
                    .send(Answer {
                        id: t.id,
                        finalize: t.finalize,
                        text,
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        ready.recv().map_err(|_| "Could not start recognition")??;
        Ok(Self {
            tx,
            rx,
            mode,
            clean,
            samples: vec![],
            quiet: 0,
            loud: 0,
            peak: 0.,
            previous_peak: 0.,
            id: 0,
            next: cadence(mode),
            pending: false,
            draft: String::new(),
            waiting: VecDeque::new(),
            last: String::new(),
        })
    }
    fn publish(&mut self, emit: &mut impl FnMut(String, bool)) {
        let text = self
            .waiting
            .iter()
            .chain([&self.draft])
            .filter(|s| !s.is_empty())
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(" ");
        if text != self.last {
            self.last = text.clone();
            emit(text, false)
        }
    }
    fn result(&mut self, a: Answer, emit: &mut impl FnMut(String, bool)) {
        if a.finalize {
            let fallback = self.waiting.pop_front().unwrap_or_default();
            let text = if a.text.trim().is_empty() {
                fallback
            } else {
                tidy(&a.text, self.clean)
            };
            emit(text, true);
            self.last.clear()
        } else {
            self.pending = false;
            if a.id == self.id && !a.text.is_empty() {
                self.draft = tidy(&a.text, self.clean)
            }
        }
        self.publish(emit)
    }
    pub fn poll(&mut self, emit: &mut impl FnMut(String, bool)) -> Result<(), String> {
        loop {
            match self.rx.try_recv() {
                Ok(a) => self.result(a, emit),
                Err(TryRecvError::Empty) => return Ok(()),
                Err(_) => return Err("Recognition worker stopped".into()),
            }
        }
    }
    fn seal(&mut self, emit: &mut impl FnMut(String, bool)) -> Result<(), String> {
        if self.loud >= RATE / 6 || !self.draft.is_empty() {
            let verify_tail = self.mode == 3
                && faint_tail(
                    self.previous_peak,
                    self.peak,
                    self.samples.len().saturating_sub(self.quiet),
                );
            self.previous_peak = self.peak;
            self.tx
                .send(Task {
                    verify_tail,
                    audio: std::mem::take(&mut self.samples),
                    id: self.id,
                    finalize: true,
                })
                .map_err(|_| "Could not finalize speech")?;
            let draft = std::mem::take(&mut self.draft);
            self.waiting
                .push_back(if verify_tail { String::new() } else { draft });
        }
        self.samples.clear();
        self.quiet = 0;
        self.loud = 0;
        self.peak = 0.;
        self.id += 1;
        self.next = cadence(self.mode);
        self.publish(emit);
        Ok(())
    }
    pub fn push(
        &mut self,
        data: &[f32],
        emit: &mut impl FnMut(String, bool),
    ) -> Result<(), String> {
        self.poll(emit)?;
        for part in data.chunks(320) {
            let rms = (part.iter().map(|x| x * x).sum::<f32>() / part.len() as f32).sqrt();
            self.peak = rms.max(self.peak * 0.998);
            if rms < (self.peak * 0.055).clamp(0.0007, 0.008) {
                self.quiet += part.len();
                if self.loud == 0 && self.samples.len() >= RATE / 4 {
                    self.samples.drain(..part.len());
                }
            } else {
                self.quiet = 0;
                self.loud += part.len()
            }
            self.samples.extend_from_slice(part);
            let n = self.samples.len();
            if should_finalize(self.mode, n, self.quiet) {
                self.seal(emit)?
            } else if n >= self.next
                && (self.mode == 1 || self.quiet < RATE / 5)
                && !self.pending
                && self.waiting.is_empty()
                && self.loud >= RATE / 6
            {
                if self
                    .tx
                    .try_send(Task {
                        audio: self.samples.clone(),
                        id: self.id,
                        finalize: false,
                        verify_tail: false,
                    })
                    .is_ok()
                {
                    self.pending = true;
                    self.next = n + cadence(self.mode)
                }
            }
        }
        Ok(())
    }
    pub fn finish(&mut self, emit: &mut impl FnMut(String, bool)) -> Result<(), String> {
        self.seal(emit)?;
        self.previous_peak = 0.;
        while !self.waiting.is_empty() {
            let a = self.rx.recv().map_err(|_| "Could not finish recognition")?;
            self.result(a, emit)
        }
        Ok(())
    }
}
// A short hesitation should not split a phrase before the model has enough context.
fn should_finalize(mode: usize, n: usize, quiet: usize) -> bool {
    let (gap, limit) = if mode == 2 {
        (
            if n > 12 * RATE {
                2240
            } else if n > 8 * RATE {
                6400
            } else {
                13600
            },
            16,
        )
    } else {
        (
            if n >= 11 * RATE {
                1600
            } else if n >= 6 * RATE {
                6720
            } else {
                14400
            },
            15,
        )
    };
    quiet >= gap || n >= limit * RATE
}
fn faint_tail(previous: f32, peak: f32, span: usize) -> bool {
    span <= RATE * 6 / 5 && peak < 0.02 && peak < previous * 0.06
}
fn draft_paths(mode: usize) -> i32 {
    if mode == 1 {
        1
    } else {
        4
    }
}
fn cadence(mode: usize) -> usize {
    match mode {
        1 => 22400,
        2 => 11200,
        _ => 7680,
    }
}
#[test]
fn clean_fillers() {
    assert_eq!(tidy("Um, I like UH, apples.", true), "I like apples.");
}
#[test]
fn brief_pause_keeps_balanced_context() {
    assert!(should_finalize(1, 7 * RATE, RATE / 2));
    assert!(!should_finalize(2, 7 * RATE, RATE / 2));
    assert!(should_finalize(2, 7 * RATE, RATE));
    assert!(should_finalize(2, 16 * RATE, 0));
}
#[test]
fn draft_modes() {
    assert_eq!(draft_paths(1), 1);
    assert_eq!(draft_paths(2), 4);
    assert_eq!(draft_paths(3), 4);
}
#[test]
fn verify_only_short_faint_tails() {
    assert!(faint_tail(0.2, 0.005, RATE / 2));
    assert!(!faint_tail(0., 0.005, RATE / 2));
    assert!(!faint_tail(0.2, 0.005, 2 * RATE));
    assert!(!faint_tail(0.2, 0.05, RATE / 2));
}
