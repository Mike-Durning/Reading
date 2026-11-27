# AGENTS.md: Shared application values
## 1. Identity & Context
- Inherits: Follows the architecture defined in ../../AGENTS.md and ../../ARCHITECTURE.md.
- Role and scope: Own serialized settings, document metadata, and visit records; no I/O or egui.
## 2. Invariants & Constraints
- Split Rust files by semantic responsibility; target fewer than 200 lines.
- Performance is mandatory. Respect the grand strategy and 50–14,400 WPM invariant.
- Add AGENTS.md to every new child directory and update this guide when ownership changes.
- Preserve original document bytes, Unicode graphemes, and repository-local data.
## 3. Component Architecture
| Component | Responsibility | Pattern |
| :--- | :--- | :--- |
| Domain facade | Narrow sibling-facing interface | Encapsulation |
| Intent modules | settings.rs: validated speed/display/timing preferences; document.rs: library record; session.rs: visit counters. | Single responsibility |
## 4. Data Flow (Inbound/Outbound)
- Input: Validated preferences and source metadata.
- Processing: Own serialized settings, document metadata, and visit records; no I/O or egui.
- Output: Versioned serializable records consumed by app, library, and reading.
## 5. Typical AI Task Patterns
- Keep tests deterministic and domain-specific; update behavior tests when contracts change.
- Keep sibling coupling through module facades and shared model values.
