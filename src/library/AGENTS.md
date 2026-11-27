# AGENTS.md: Repository-local library
## 1. Identity & Context
- Inherits: Follows the architecture defined in ../../AGENTS.md and ../../ARCHITECTURE.md.
- Role and scope: Own lossless source copies, compression and versioned metadata under the locked root.
## 2. Invariants & Constraints
- Split Rust files by semantic responsibility; target fewer than 200 lines.
- Performance is mandatory. Respect the grand strategy and 50–14,400 WPM invariant.
- Add AGENTS.md to every new child directory and update this guide when ownership changes.
- Preserve original document bytes, Unicode graphemes, and repository-local data.
## 3. Component Architecture
| Component | Responsibility | Pattern |
| :--- | :--- | :--- |
| Domain facade | Narrow sibling-facing interface | Encapsulation |
| Paths / metadata | paths.rs: validated IDs; atomic.rs: replacement/backups; catalog.rs: records, preferences, recovery and saves | Single writer |
| Payloads | payload.rs: lossless archives, text-only reads, committed storage metrics; operations.rs: import/open/compress | Format adapter |
| Tests | tests.rs: copies, deduplication, formats, compression; recovery_tests.rs: interrupted writes, metadata repair, locking | Isolated fixture libraries |
## 4. Data Flow (Inbound/Outbound)
- Input: Worker operations with document IDs, bytes, and snapshots.
- Processing: Own lossless source copies, compression and versioned metadata under the locked root.
- Output: Persisted archives/metadata plus loaded text and library records.
## 5. Typical AI Task Patterns
- Keep tests deterministic and domain-specific; update behavior tests when contracts change.
- Keep sibling coupling through module facades and shared model values.
