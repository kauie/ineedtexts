<h1 align="center"><img src="docs/mark.svg" width="34" alt=""> ineedtexts</h1>

<p align="center">Read what your teacher just said. Copy the part you need while class keeps going.</p>

<p align="center">
  <a href="https://github.com/kauie/ineedtexts/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/kauie/ineedtexts?color=55e2b5&amp;labelColor=142b33"></a>
  <a href="https://github.com/kauie/ineedtexts/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/kauie/ineedtexts/total?color=55e2b5&amp;labelColor=142b33"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-55e2b5?labelColor=142b33"></a>
</p>

<p align="center"><img src="docs/listen.svg" width="800" alt="A sound wave turns into lines of text over a mountain lake"></p>

<p align="center">
  <strong><a href="https://github.com/kauie/ineedtexts/releases/latest/download/ineedtexts-setup.exe">Download for Windows x64</a></strong> ·
  <a href="https://github.com/kauie/ineedtexts/releases/latest/download/ineedtexts-portable.zip">Portable ZIP</a> ·
  <a href="#controls">Controls</a> ·
  <a href="https://github.com/kauie/ineedtexts/issues/new">Report a bug</a>
</p>

ineedtexts turns English speech playing through your speakers or headphones into live text. It runs on your CPU, works offline and leaves your microphone alone. No account or per-minute fees.

## Get started

1. Run the installer or extract the entire portable ZIP to a folder you can write to. Open **ineedtexts**.
2. Choose your class app or the playback device you hear. Click **Start live** and wait for **Live**.
3. Highlight a passage and press <kbd>Ctrl</kbd> + <kbd>C</kbd>. To copy everything, press <kbd>Ctrl</kbd> + <kbd>A</kbd> first.

The latest words can change as the speaker finishes a thought. Select a passage to keep it steady while you copy. Use **Jump to live** to catch up.

<p align="center"><img src="docs/transcript.png" width="800" alt="The Windows app showing a sample lecture transcript"></p>

## Speech modes

Start with **Balanced**. If your class starts to stutter, try **Low-end**. If names or phrases keep coming out wrong, try **Ultra**.

| Mode | How it listens | Draft interval¹ |
| --- | --- | ---: |
| Low-end | Uses one CPU thread and the included English model | 1.4 s |
| Balanced | Weighs four possible word sequences and keeps more context across pauses | 0.7 s |
| Ultra | Shows quick drafts, then checks phrases with a larger model at pauses or after 15 seconds | 0.48 s |

¹ These are target intervals. Your CPU and the length of the phrase affect when words appear. [See the results from 52 speech clips](BENCHMARKS.md).

**Auto** picks a mode based on your CPU and installed models. It never downloads anything. To add Ultra, open **Settings → Speech models → Download Ultra**. Allow 1.2 GB of free space for the 482 MB download and extraction. The model uses 661 MB once installed.

## Controls

| Default shortcut | Action |
| --- | --- |
| Ctrl + Shift + Space | Start or pause transcription |
| Ctrl + Shift + M | Toggle compact mode |
| Ctrl + Shift + T | Keep the window on top or unpin it |
| Ctrl + Shift + P | Let clicks pass through the window or restore mouse control |

Use **Edit** to correct earlier text. Click **Stop** to finish the last phrase, then find your notes in **History**.

**Hide to tray** keeps transcription running. Click the tray icon to bring the window back or right-click for controls. The window’s **×** closes the app.

## Privacy and storage

Only transcribe sessions you have permission to capture. A browser can include sound from other tabs. Choosing a playback device includes other apps using that device.

Audio stays in memory. The app saves transcripts and settings as unencrypted files beside the executable. Keep that folder private. To upgrade, close the app and install or extract into the same folder.

[User guide and model credits](docs/USAGE.md) · [Build from source](BUILD.md) · [MIT license](LICENSE)

Made by [@kauie](https://github.com/kauie)
