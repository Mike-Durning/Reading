# AGENTS.md: Reading
## 1. Identity & Context
- Role: Maintain an offline Windows RSVP desktop reader.
- Scope: Follow ARCHITECTURE.md; preserve repository-local user data and the upstream MIT notice.
## 2. Invariants & Constraints
- Keep Rust files below 200 lines where practical; split by responsibility and semantic names.
- Every directory under src must contain an inherited AGENTS.md; update it with code changes.
- Reading speed is 50–14,400 WPM everywhere. Never cap the engine at the rendering cadence.
- Performance is mandatory: no file parsing, compression, font discovery, or disk writes in UI rendering.
- User data belongs under .local/library; do not fall back silently to AppData.
- Use tracing for diagnostics; no document text or private contents in logs.
## 3. Component Architecture
| Domain | Responsibility | Pattern |
| :--- | :--- | :--- |
| model | Serializable contracts | Value types |
| reading | Playback, tokenization, focal letters, timing | Deterministic state machine |
| documents | PDF/EPUB/text extraction | Format adapters |
| library | Local copies, compression, atomic metadata | Single writer |
| typography | Font discovery and local font assets | Asset catalog |
| app | Commands, worker events, lifecycle | Orchestrator |
| ui | Panels, typography layout, controls | Views emitting commands |
| platform | Native dialogs and library location | Platform boundary |
## 4. Data Flow (Inbound/Outbound)
- Input: Native file selection, dropped paths, pasted text, and user commands.
- Processing: app sends jobs to the library worker; documents extracts text, reading prepares words, typography loads selected fonts.
- Output: Worker results update app state; ui paints that state and emits commands. Metadata and lossless payload copies persist inside the library.
## 5. Typical AI Task Patterns
- Update source-domain guidance and MODULE-MODULARIZATION.md when responsibilities move.
- Run cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test, and cargo build --release --locked.
- Use fixtures and deterministic clocks for behavior tests; visually inspect the executable after UI changes.
