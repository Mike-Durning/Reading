# AGENTS.md: Deterministic RSVP playback
## 1. Identity & Context
- Inherits: Follows the architecture defined in ../../AGENTS.md and ../../ARCHITECTURE.md.
- Role and scope: Own Unicode tokens, focal letters, timing, and cursor states; no filesystem, threads, or egui.
## 2. Invariants & Constraints
- Split Rust files by semantic responsibility; target fewer than 200 lines.
- Performance is mandatory. Respect the grand strategy and 50–14,400 WPM invariant.
- Add AGENTS.md to every new child directory and update this guide when ownership changes.
- Preserve original document bytes, Unicode graphemes, and repository-local data.
## 3. Component Architecture
| Component | Responsibility | Pattern |
| :--- | :--- | :--- |
| Domain facade | Narrow sibling-facing interface | Encapsulation |
| Intent modules | engine.rs: elapsed deadlines; playback.rs: explicit actions; timing.rs: word durations; words.rs: grapheme-safe focal slices. | Single responsibility |
## 4. Data Flow (Inbound/Outbound)
- Input: Text, settings, monotonic timestamps, and playback commands.
- Processing: Own Unicode tokens, focal letters, timing, and cursor states; no filesystem, threads, or egui.
- Output: Current word, state, progress, words advanced, and active time.
## 5. Typical AI Task Patterns
- Keep tests deterministic and domain-specific; update behavior tests when contracts change.
- Keep sibling coupling through module facades and shared model values.
