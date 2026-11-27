# AGENTS.md: Font asset catalog
## 1. Identity & Context
- Inherits: Follows the architecture defined in ../../AGENTS.md and ../../ARCHITECTURE.md.
- Role and scope: Discover system fonts and validate/copy chosen fonts; never scan or read fonts while painting.
## 2. Invariants & Constraints
- Split Rust files by semantic responsibility; target fewer than 200 lines.
- Performance is mandatory. Respect the grand strategy and 50–14,400 WPM invariant.
- Add AGENTS.md to every new child directory and update this guide when ownership changes.
- Preserve original document bytes, Unicode graphemes, and repository-local data.
## 3. Component Architecture
| Component | Responsibility | Pattern |
| :--- | :--- | :--- |
| Domain facade | Narrow sibling-facing interface | Encapsulation |
| Catalog | catalog.rs: system/local faces and stored asset descriptors | Asset catalog |
| Loading | loading.rs: validation, copied font bytes, face indices, hash integrity | Deduplicated assets |
| Tests | tests.rs: copy/restore without original files, invalid fonts and deduplication | Isolated fixture libraries |
## 4. Data Flow (Inbound/Outbound)
- Input: System font locations, custom font paths, or saved font keys.
- Processing: Discover system fonts and validate/copy chosen fonts; never scan or read fonts while painting.
- Output: Font choices and validated font bytes/face index for egui.
## 5. Typical AI Task Patterns
- Keep tests deterministic and domain-specific; update behavior tests when contracts change.
- Keep sibling coupling through module facades and shared model values.
