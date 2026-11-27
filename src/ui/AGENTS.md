# AGENTS.md: Native reading interface
## 1. Identity & Context
- Inherits: Follows the architecture defined in ../../AGENTS.md and ../../ARCHITECTURE.md.
- Role and scope: Render state and emit commands; no file I/O, extraction, or metadata writes.
## 2. Invariants & Constraints
- Split Rust files by semantic responsibility; target fewer than 200 lines.
- Performance is mandatory. Respect the grand strategy and 50–14,400 WPM invariant.
- Add AGENTS.md to every new child directory and update this guide when ownership changes.
- Preserve original document bytes, Unicode graphemes, and repository-local data.
## 3. Component Architecture
| Component | Responsibility | Pattern |
| :--- | :--- | :--- |
| Domain facade | Narrow sibling-facing interface | Encapsulation |
| Reader | reader.rs: measured focal layout, context words, adaptive font size; reader_tests.rs: focal alignment and words-only rendering | Measured glyph layout |
| Controls | header.rs: document actions; transport.rs: playback and speed; visibility.rs: inactivity policy | Commands |
| Library | library.rs: documents/recents; history.rs: visits; formatting.rs: dates, sizes, time | Immutable views |
| Dialogs | settings.rs: display; timing_settings.rs: pace/pauses; storage_settings.rs: data/focus; fonts.rs/input.rs/jump.rs: font, text, position | Transient state |
## 4. Data Flow (Inbound/Outbound)
- Input: Immutable application views and transient interface state.
- Processing: Render state and emit commands; no file I/O, extraction, or metadata writes.
- Output: Painted egui widgets and typed user commands.
## 5. Typical AI Task Patterns
- Keep tests deterministic and domain-specific; update behavior tests when contracts change.
- Keep sibling coupling through module facades and shared model values.
- Verify the full-width seek bar and wrapped transport controls at compact and maximized sizes; keep the focal glyph centered when panels hide.
- Text editing, dialogs, and pending native operations suppress auto-hide so input controls cannot disappear while in use.
