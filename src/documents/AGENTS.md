# AGENTS.md: Document text extraction
## 1. Identity & Context
- Inherits: Follows the architecture defined in ../../AGENTS.md and ../../ARCHITECTURE.md.
- Role and scope: Read supplied bytes into text; never write files or fetch external content.
## 2. Invariants & Constraints
- Split Rust files by semantic responsibility; target fewer than 200 lines.
- Performance is mandatory. Respect the grand strategy and 50–14,400 WPM invariant.
- Add AGENTS.md to every new child directory and update this guide when ownership changes.
- Preserve original document bytes, Unicode graphemes, and repository-local data.
## 3. Component Architecture
| Component | Responsibility | Pattern |
| :--- | :--- | :--- |
| Domain facade | Narrow sibling-facing interface | Encapsulation |
| Intent modules | mod.rs: format dispatch; epub.rs: container/package/spine; html.rs: block-aware text. | Single responsibility |
## 4. Data Flow (Inbound/Outbound)
- Input: PDF, EPUB, UTF-8 text bytes, or pasted text.
- Processing: Read supplied bytes into text; never write files or fetch external content.
- Output: Normalized text and a document title, or an actionable error.
## 5. Typical AI Task Patterns
- Keep tests deterministic and domain-specific; update behavior tests when contracts change.
- Keep sibling coupling through module facades and shared model values.
