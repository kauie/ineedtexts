# Build and test ineedtexts 1.0.0

Use Windows x64, a current stable Rust toolchain, and NSIS 3.11. This release uses the x86_64-pc-windows-gnu target and MinGW binutils. Keep the source directory and the extracted portable ineedtexts folder next to each other. Name the checkout source and the extracted app folder ineedtexts. The installer reads its README.md from the app folder. Use docs/USAGE.md for that file.

1. Run `cargo build --release --locked` in the source directory. To embed the executable icon with MinGW, build `app.o` with `windres app.rc -O coff -o app.o` and run `cargo rustc --release --locked -- -C link-arg=app.o`.
2. Copy the built executable to the portable folder with the three DLLs, the english model, licenses, LICENSE and README.md. The C bindings use sherpa-onnx v1.12.39 with ONNX Runtime 1.24.4, CPU, shared MT, no TTS. Keep the DLLs beside the executable.
3. Run `makensis installer.nsi`. The script includes only the app, its three DLLs, licenses, documentation and the compact model. Never distribute the whole working directory as it may contain private sessions.
4. To extract the package for a smoke test without registering an installation, run `ineedtexts-setup.exe /S /PORTABLE /D=C:\path\to\an-empty-folder`. The destination must be an absolute path and the final argument.

## Tests

Run `cargo test --release --no-run`, copy the same three DLLs beside the reported test executable, then run `cargo test --release`. The optional tests change directories and must run in separate processes. Use a scratch copy of the app and fresh test folders.

- For recognition tests, put matched 16 kHz mono PCM16 WAV and TXT files in SPEECH_TEST. Set MODELS to Low-end;Balanced;Ultra and run `cargo test --release accents -- --ignored --nocapture`. Install Ultra first for that mode. The paced test uses 0.wav and MODE set to 1, 2 or 3.
- For Windows process capture set TEST_WAV to a 16 kHz mono reference WAV of the LibriSpeech yellow lamps passage. The loopback test plays it quietly and captures only the test process.
- Set APP_TEST to a fresh extracted base folder to test offline_base. Transfer tests use disposable MODEL_SANDBOX directories. transfer_controls needs a folder named transfer-test. resume_archive needs resume-test and the first 481,440,461 bytes of the official Ultra archive in ultra.tar.bz2.part. install_cached expects the complete archive.


