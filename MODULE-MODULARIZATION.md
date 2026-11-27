# Module modularization
Rust source files target fewer than 200 lines. Each domain has its own inherited AGENTS.md.
| Domain | Intent groups |
| :--- | :--- |
| model | Settings, document records, reading-session records |
| reading | Clock-driven engine, playback commands, word timing, Unicode tokens, tests |
| documents | Format dispatch, EPUB package/spine extraction, HTML text, fixtures |
| library | Path validation, atomic JSON, payload archives/text-only reads, catalog, operations, round-trip and recovery tests |
| typography | Font catalog discovery and copied font loading |
| platform | Data-root selection and native file dialogs |
| app | Startup, command contracts, worker queue, actions, events, lifecycle, keyboard |
| ui | Theme, reader canvas, header, transport, library/history, display/timing/storage settings, text input, jump, font picker, formatting, visibility |
Current verification: 55 Rust source files, a largest file of 182 lines, and inherited AGENTS.md guidance in every source directory. There are no file-size exceptions. Update this inventory and document any exception before introducing a larger source file.
