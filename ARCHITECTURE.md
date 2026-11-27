# Reading architecture
Reading is one Rust 2024 Cargo package with a thin native binary and a private-domain library launcher.
The Cargo default target is Windows MSVC with a statically linked Microsoft C runtime for single-executable distribution. Host build tools and procedural macros keep the host configuration.
## Ownership
The app orchestrates typed commands and worker results. UI components render immutable views and emit commands. The reading engine owns time and cursor advancement, never egui or disk access. Shared serializable value types live in model.
## Data flow
User input → UI commands → app → worker jobs → library / documents / typography → worker events → app / reading → UI.
The worker owns the library lock and serializes storage changes. Extraction and token preparation happen on that worker. Engine ticks run against a monotonic clock; multiple deadlines can pass between rendered frames.
## Persistence
The default root is the compiled repository's .local/library, independent of working directory. An explicit --library-dir path is available for isolated tests or intentional relocation.
Each SHA-256 document directory stores metadata.json plus payload.zip. The archive contains original and text.txt entries; metadata includes schema version, document information, reading settings/progress, and session visits. Archive methods are Stored or Rust Deflate.
Atomic replacement keeps metadata.json.bak as the previous-good snapshot. Import directories are staged before publishing. Compression rewrites only payloads and storage metrics. Selected system/custom font files are copied once into fonts with face descriptors.
## Timing
WPM has one shared 50–14,400 range. Position follows elapsed word deadlines, including punctuation, long-word modifiers, and periodic breaks. Rendering shows the latest due word. Words advanced count completed word intervals; seeks do not count. At finish, the last word remains and progress reaches 100%.
## Boundaries
Only the library worker performs managed writes. Only platform creates native dialogs. Typography resolves fonts; UI measures displayed glyphs to anchor the red focal letter. No network, browser runtime, OCR, or DRM processing is used at runtime.
