# Reading
A native, offline RSVP reading desk for Windows, written in Rust with egui.
## Run
Open dist/Reading.exe after building the release, or run:
```powershell
cargo run --release --locked
```
Rust 1.95 and Microsoft C++ Build Tools are required to build. The pinned toolchain is selected automatically. The Windows build statically links the Microsoft C runtime, so the release executable does not need a separate Visual C++ runtime installation.
```powershell
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --release --all-targets --locked
cargo build --release --locked
New-Item -ItemType Directory -Force -Path dist
Copy-Item -LiteralPath target/x86_64-pc-windows-msvc/release/reading.exe -Destination dist/Reading.exe
```
## Read
Open or drop PDF, EPUB, and UTF-8 TXT files. Paste text with an optional title, or choose Try a sample. Accepted documents are copied into your library. Importing identical bytes opens the existing entry and retains its progress.
The red focal letter stays centered. Choose a bundled, installed Windows, or custom TTF/OTF font; change its size or show 1, 3, 5, or 7 context words. Selected external font bytes are copied locally.
Set any integer pace from 50 to **14,400 WPM** through the number field or logarithmic slider. At 14,400 WPM the engine advances 240 words per second before optional timing modifiers. Progress follows elapsed deadlines even if rendering is slower; the screen shows the latest due word. A display cannot physically show more distinct full frames than its refresh rate.
Punctuation, long-word delays, periodic breaks, and fades are configurable. Fades become shorter or fully opaque when there is insufficient animation time. The remaining-time label is a base-WPM estimate; timing modifiers add time.
Automatic focus hides every app control after two seconds without pointer activity while playing. Moving the mouse, pausing, or finishing reveals controls. Use F11 for a screen without the window frame. Playback pauses when the application loses focus.
## Shortcuts
| Key | Action |
| :--- | :--- |
| Space | Play / pause / resume |
| Left / Right | Previous / next word; pause playback |
| Up / Down | Increase / decrease speed by 25 WPM |
| G | Jump to a one-based word number or percentage |
| Ctrl+O | Import documents |
| Ctrl+S | Save now |
| F11 | Toggle fullscreen |
| Escape | Close a dialog, or pause/reveal controls and exit fullscreen |
Text fields keep normal typing and editing shortcuts. Playback completion retains the final word at 100%; Play then starts again. Stop resets to the beginning.
## Local data
The default data directory is **D:\Main\Projects\Reading\.local\library** for this build, anchored to the source repository rather than the working directory. No cloud account or browser runtime is required. The app makes no network requests.
- documents/<SHA-256>/metadata.json: title, dates, word count, preferences, progress, and reading visits.
- documents/<SHA-256>/payload.zip: lossless original bytes and cached normalized text.
- fonts/: deduplicated copied font bytes and face descriptors.
- preferences.json: global compression/focus settings and last document.
- temporary/: reserved for local temporary work.
- reading.log: local operation diagnostics without document contents.
Library, recent documents, and history stay available without the originals. Sessions record document visits, positions, words advanced during timed playback, and active playback time; seeking does not add words. Dates are stored as UTC milliseconds and displayed in local time.
New document copies use Rust-backed ZIP Deflate by default. Compress or uncompress individual documents, or all documents in Settings. Stored size and compression savings are measured; already-compressed source files may offer little additional saving.
Progress saves every five seconds while playing, on pause/switch, and at normal shutdown. Restarts reopen the last document paused. Atomic metadata saves retain a previous-good .bak file. Only one process can write a given library.
For a deliberately separate library, use an absolute path:
```powershell
.\dist\Reading.exe --library-dir D:\Main\Projects\Reading\.local\another-library
```
Back up the entire library directory while the app is closed. Library data, test outputs, build outputs, and release binaries are Git-ignored.
## Supported documents
PDF import extracts embedded text in page order. EPUB import follows the package spine, resolves internal chapter paths, decodes HTML entities, and omits scripts/styles. Text normalization preserves punctuation. Original bytes are retained separately.
Initial qualification covers Windows and left-to-right text. OCR, DRM-protected EPUBs, password-protected PDFs, and Arabic/Hebrew layout qualification are outside this version. Import limits are 512 MiB per source, 128 MiB extracted text, and 32 MiB per EPUB section; fonts are limited to 64 MiB. Import failures leave the active document available.
## Architecture
See ARCHITECTURE.md for ownership/data flow, AGENTS.md and inherited source-domain guides for maintenance rules, and MODULE-MODULARIZATION.md for file responsibilities. Rust source files target fewer than 200 lines. The only public library entry point is run().
## Attribution
Inspired by thomaskolmans/rsvp-reading: https://github.com/thomaskolmans/rsvp-reading (MIT). Its RSVP behavior and focal-letter conventions inform this native reimplementation. See THIRD_PARTY_NOTICES.md and LICENSE.
