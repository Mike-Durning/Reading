# AGENTS.md: Application orchestration
## 1. Identity & Context
- Inherits: Follows the architecture defined in ../../AGENTS.md and ../../ARCHITECTURE.md.
- Role and scope: Own UI state, command routing and worker lifecycle; never parse files in paint code.
## 2. Invariants & Constraints
- Split Rust files by semantic responsibility; target fewer than 200 lines.
- Performance is mandatory. Respect the grand strategy and 50–14,400 WPM invariant.
- Add AGENTS.md to every new child directory and update this guide when ownership changes.
- Preserve original document bytes, Unicode graphemes, and repository-local data.
## 3. Component Architecture
| Component | Responsibility | Pattern |
| :--- | :--- | :--- |
| Domain facade | Narrow sibling-facing interface | Encapsulation |
| Intent modules | messages.rs: commands/jobs/events; worker.rs: serialized worker; actions.rs: user intents; events.rs: results; lifecycle.rs: checkpoints/shutdown; keyboard.rs: shortcuts. | Single responsibility |
## 4. Data Flow (Inbound/Outbound)
- Input: UI commands, worker events, monotonic time.
- Processing: Own UI state, command routing and worker lifecycle; never parse files in paint code.
- Output: Worker jobs, reader transitions, persistence snapshots, immutable UI views.
## 5. Typical AI Task Patterns
- Keep tests deterministic and domain-specific; update behavior tests when contracts change.
- Keep sibling coupling through module facades and shared model values.
- Keyboard routing must use text_edit_focused(), not general widget focus, so clicking Play does not disable Space or arrow shortcuts.
