# ineedtexts 1.0.0

By [@kauie](https://github.com/kauie)

## Get started

1. Run the installer, or extract the entire portable ZIP to a writable folder. Open ineedtexts.
2. Choose the class app or the output you hear. Browser capture can include other tabs. Only transcribe sessions you have permission to capture.
3. Click **Start live**. Wait for Live before class. Highlight text and press Ctrl+C, or use Ctrl+A then Ctrl+C. Jump to live returns to the latest wording.
4. Click Stop to finish the last phrase. Search, rename or delete notes in History. Hide to tray keeps the app working. Click the tray icon to restore the window. Right-click it for controls. Close exits.

Early words can change as more speech arrives. The app protects selected text while you copy. Click Edit to change earlier phrases. Always on top is in Settings → Appearance. Its default shortcut is Ctrl+Shift+T.

## Choose a mode

- **Low-end** uses one CPU thread and requests a fresh draft roughly every 1.4 seconds.
- **Balanced** compares four possible word sequences using the included Parakeet 110M model. It requests a draft about every 0.7 seconds and keeps more context across brief pauses. Continuous speech can take up to 16 seconds plus processing time to finalize.
- **Ultra** requests four-candidate drafts about every 0.48 seconds. Parakeet v2 rechecks the audio at pauses or after 15 seconds. For a short, very faint sound immediately following speech, a one-word result is suppressed if the smaller model hears nothing. A very quiet reply can occasionally be missed. No new model download is required if you already have Ultra.
- **Auto** uses Low-end with up to three logical processors. It picks Ultra with at least eight when installed, and Balanced otherwise. Auto never starts a download.

Open **Settings → Speech models → Download Ultra**. The app downloads a 482 MB archive from GitHub, verifies it, extracts four files, and checks them before use. Keep 1.2 GB free while installing. The installed model takes 661 MB. You can pause, resume or cancel a transfer, and use the included modes during the download. Once installed, select Ultra. Removing Ultra keeps your transcripts.

## Privacy and upgrades

Speech is processed locally in memory. The app uses playback audio and does not access your microphone. History and preferences are stored unencrypted beside the executable. Keep the folder private. No sign-in, source code, GPU, or internet connection is required for the included modes.

Close the app to upgrade. Install or extract into the same folder to reuse your notes, settings and Ultra files. A fresh folder starts with an empty history. Uninstalling leaves notes, preferences and optional model data in place. Remove Ultra from Settings first if you want the space back.

## License and models

The Rust app uses the MIT license. See licenses for third-party notices. Both English speech models were trained by NVIDIA and exported to INT8 ONNX by sherpa-onnx. They are provided under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The exported model files are unchanged.

- [Parakeet TDT-CTC 110M](https://huggingface.co/nvidia/parakeet-tdt_ctc-110m) and [the included transducer export](https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet_tdt_transducer_110m-en-36000-int8.tar.bz2)
- [Parakeet TDT 0.6B v2](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2) and [the optional Ultra export](https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8.tar.bz2)

