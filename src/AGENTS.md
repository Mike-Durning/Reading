# AGENTS.md: Source domains
## 1. Identity & Context
- Inherits: Follows ../AGENTS.md and ../ARCHITECTURE.md.
- Role: Compose the private source domains behind the public launcher in lib.rs.
- Scope: main.rs handles process startup errors; domain code owns application behavior.
## 2. Invariants & Constraints
- Each source directory must have AGENTS.md. Split files by intent, targeting fewer than 200 lines.
- No unsafe application code. Use tracing and keep document contents out of diagnostics.
- The engine supports the full 50–14,400 WPM range; rendering cadence is separate.
- Keep font discovery, extraction, and disk operations out of render paths.
## 3. Component Architecture
| Path | Responsibility | Pattern |
| :--- | :--- | :--- |
| lib.rs / main.rs | Launcher and startup | Thin entry points |
| app / ui | Orchestration and presentation | Commands and views |
| reading / model | Deterministic behavior and contracts | State machine and value types |
| library / documents / typography / platform | Managed assets and OS boundary | Worker-owned adapters |
| test_support.rs | Synthetic PDF/EPUB fixtures and isolated local test roots | Test-only support |
## 4. Data Flow (Inbound/Outbound)
- Input: Startup arguments and native user events.
- Processing: app maps commands to pure engine transitions or worker jobs.
- Output: ui paints snapshots; worker commits local archives and metadata.
## 5. Typical AI Task Patterns
- Keep the public API to run(); add domain tests beside their owning behavior.
- Use test_support for isolated repository-local fixtures; do not touch a real user's library in tests.
