# AGENTS.md: Native OS integration
## 1. Identity & Context
- Inherits: Follows the architecture defined in ../../AGENTS.md and ../../ARCHITECTURE.md.
- Role and scope: Own dialogs and data-root selection; no reader or library business logic.
## 2. Invariants & Constraints
- Split Rust files by semantic responsibility; target fewer than 200 lines.
- Performance is mandatory. Respect the grand strategy and 50–14,400 WPM invariant.
- Add AGENTS.md to every new child directory and update this guide when ownership changes.
- Preserve original document bytes, Unicode graphemes, and repository-local data.
## 3. Component Architecture
| Component | Responsibility | Pattern |
| :--- | :--- | :--- |
| Domain facade | Narrow sibling-facing interface | Encapsulation |
| Intent modules | mod.rs: repository-rooted paths; dialog.rs: native document/font selection. | Single responsibility |
## 4. Data Flow (Inbound/Outbound)
- Input: Startup arguments or an explicit dialog job.
- Processing: Own dialogs and data-root selection; no reader or library business logic.
- Output: A data-root path or selected local paths.
## 5. Typical AI Task Patterns
- Keep tests deterministic and domain-specific; update behavior tests when contracts change.
- Keep sibling coupling through module facades and shared model values.
