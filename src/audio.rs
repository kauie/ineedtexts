use std::{
    sync::{
        atomic::{AtomicU8, Ordering::Relaxed},
        mpsc::*,
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use wasapi::*;
#[derive(Clone, PartialEq, Debug)]
pub enum Source {
    Default,
    Device(String),
    App(u32),
}
pub enum Event {
    Live,
    Text(String, bool),
    Error(String),
    End,
    Level(f32, u64),
}
pub struct Job {
    pub state: Arc<AtomicU8>,
    pub rx: Receiver<Event>,
}
pub const RUN: u8 = 0;
pub const PAUSE: u8 = 1;
pub const STOP: u8 = 2;
pub fn sources() -> Vec<(Source, String)> {
    let mut out = vec![(Source::Default, "System audio · Default output".into())];
    if let Ok(d) = DeviceEnumerator::new().and_then(|e| e.get_device_collection(Direction::Render))
    {
        for device in (&d).into_iter().flatten() {
            if let (Ok(id), Ok(n)) = (device.get_id(), device.get_friendlyname()) {
                out.push((Source::Device(id), n))
            }
        }
    }
    for (id, n) in crate::win::apps() {
        out.push((Source::App(id), format!("App · {n} ({id})")))
    }
    out
}
type Packet = (Instant, Vec<f32>);
fn capture(
    chunk: usize,
    src: Source,
    state: Arc<AtomicU8>,
    tx: SyncSender<Packet>,
    events: Sender<Event>,
) -> Result<(), Box<dyn std::error::Error>> {
    initialize_mta().ok()?;
    let mut client = match src {
        Source::App(p) => AudioClient::new_application_loopback_client(p, true)?,
        s => {
            let e = DeviceEnumerator::new()?;
            let d = if let Source::Device(id) = s {
                e.get_device(&id)?
            } else {
                e.get_default_device(Direction::Render)?
            };
            d.get_iaudioclient()?
        }
    };
    let fmt = WaveFormat::new(32, 32, SampleType::Float, 16000, 1, None);
    client.initialize_client(
        &fmt,
        Direction::Capture,
        StreamMode::EventsShared {
            autoconvert: true,
            buffer_duration_hns: 0,
        },
        None,
    )?;
    let ev = client.set_get_eventhandle()?;
    let reader = client.get_audiocaptureclient()?;
    client.start_stream()?;
    events.send(Event::Live)?;
    let mut buf = vec![0u8; 32000];
    let mut block = Vec::with_capacity(800);
    let mut dropped = false;
    while state.load(Relaxed) != STOP {
        let _ = ev.wait_for_event(70);
        while let Some(n) = reader.get_next_packet_size()? {
            if n == 0 {
                break;
            }
            if buf.len() < n as usize * 4 {
                buf.resize(n as usize * 4, 0)
            }
            let (frames, info) = reader.read_from_device(&mut buf)?;
            if frames == 0 {
                break;
            }
            if state.load(Relaxed) != RUN {
                block.clear();
                continue;
            }
            if info.flags.silent {
                block.resize(block.len() + frames as usize, 0.)
            } else {
                block.extend(
                    buf[..frames as usize * 4]
                        .chunks_exact(4)
                        .map(|s| f32::from_le_bytes(s.try_into().unwrap())),
                )
            }
            if block.len() >= chunk {
                let x = std::mem::replace(&mut block, Vec::with_capacity(800));
                match tx.try_send((Instant::now(), x)) {
                    Err(TrySendError::Full(_)) => {
                        if !dropped {
                            events.send(Event::Error(
                                "Audio queue full. Some speech was missed.".into(),
                            ))?;
                            dropped = true
                        }
                    }
                    Err(_) => return Ok(()),
                    Ok(_) => dropped = false,
                }
            }
        }
    }
    client.stop_stream()?;
    if !block.is_empty() {
        let _ = tx.send((Instant::now(), block));
    }
    Ok(())
}
pub fn start(
    mode: usize,
    src: Source,
    threads: i32,
    clean: bool,
    ctx: eframe::egui::Context,
) -> Job {
    let state = Arc::new(AtomicU8::new(RUN));
    let flag = state.clone();
    let (send, rx) = channel();
    thread::spawn(move || {
        let send2 = send.clone();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
            move || -> Result<(), String> {
                let mut model = crate::ultra::Recognizer::new(mode, threads, clean)?;
                let chunk = match mode {
                    1 => 3200,
                    2 => 1280,
                    3 => 320,
                    _ => {
                        if threads == 1 {
                            2400
                        } else {
                            960
                        }
                    }
                };
                let (tx, audio) = sync_channel::<Packet>(96000 / chunk);
                let notify = send2.clone();
                let cap = thread::spawn(move || {
                    capture(chunk, src, flag, tx, notify).map_err(|e| {
                        format!(
                            "Audio capture failed ({e}). Check your output or select another app."
                        )
                    })
                });
                let mut emit = |t: String, done: bool| {
                    let _ = send2.send(Event::Text(t, done));
                    ctx.request_repaint()
                };
                let mut pre = std::collections::VecDeque::<Vec<f32>>::new();
                let mut envelope = 0.001f32;
                let mut tail = 0usize;
                let mut meter = Instant::now();
                let mut peak = 0f32;
                loop {
                    let (time, mut data) = match audio
                        .recv_timeout(Duration::from_millis(120 + (chunk as u64 / 16)))
                    {
                        Ok(p) => p,
                        Err(RecvTimeoutError::Disconnected) => break,
                        Err(_) => {
                            if tail == 0 {
                                model.poll(&mut emit)?;
                                pre.clear();
                                continue;
                            }
                            (Instant::now(), vec![0.; 1920 + chunk])
                        }
                    };
                    let level = data.iter().fold(0f32, |a, x| a.max(x.abs()));
                    peak = peak.max(level);
                    if meter.elapsed().as_millis() >= 200 {
                        let _ = send2.send(Event::Level(peak, time.elapsed().as_millis() as u64));
                        peak = 0.;
                        meter = Instant::now()
                    }
                    envelope = level.max(envelope * 0.975);
                    let gain = (0.12 / envelope).clamp(1., 128.);
                    if gain > 1. {
                        for v in &mut data {
                            *v *= gain
                        }
                    }
                    model.poll(&mut emit)?;
                    if level > 0.00008 {
                        tail = 25600;
                        for p in pre.drain(..) {
                            model.push(&p, &mut emit)?;
                        }
                    }
                    if tail > 0 {
                        model.push(&data, &mut emit)?;
                        tail = tail.saturating_sub(data.len())
                    } else {
                        if pre.len() >= (3840usize.div_ceil(chunk)) {
                            pre.pop_front();
                        }
                        pre.push_back(data)
                    }
                }
                model.finish(&mut emit)?;
                cap.join()
                    .map_err(|_| "Capture thread stopped".to_string())?
            },
        ));
        match result {
            Ok(Ok(())) => (),
            Ok(Err(e)) => {
                let _ = send.send(Event::Error(e));
            }
            Err(_) => {
                let _ = send.send(Event::Error("Speech worker stopped".into()));
            }
        }
        let _ = send.send(Event::End);
    });
    Job { state, rx }
}
