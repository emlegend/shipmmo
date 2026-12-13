# Project Progress

Current phase: Phase 1 – Project Foundation

Last completed task: P011 – Create and verify .gitignore
Current task: P003 – Create minimal main.rs
Next task: P004 – Implement basic application startup

## Completed

- Repository inspected (P001)
- Initial Cargo.toml created at ship-mmo-backend/Cargo.toml with all required dependencies (P002)
- .gitignore created with Rust and Docker conventions, preserving Cargo.lock and docs (P011)
- AGENT.md created with permanent project instructions
- TASKS.md created with complete development roadmap (all 97 tasks)
- This PROGRESS.md created
- Local-only SECRETS_INSTRUCTIONS.md created and added to .gitignore (not a tracked roadmap task; GitHub repo https://github.com/emlegend/shipmmo handling notes, no secret values)
- AGENT.md updated with pointer/rule for SECRETS_INSTRUCTIONS.md

## Current State

- Project memory files (AGENT.md, TASKS.md, PROGRESS.md, .gitignore) exist in ship-mmo-backend/
- Cargo.toml exists in ship-mmo-backend/ with correct MMO backend dependencies
- SECRETS_INSTRUCTIONS.md exists locally in ship-mmo-backend/ and is gitignored; verify with git status / git check-ignore before any commit
- No Rust source files exist yet (src/ directory not created)
- Legacy Schiffe Versenken game files remain untouched at workspace root (index.html, app.js, style.css, PowerShell scripts, DOKUMENTATION.md, assets/, linux-server/, etc.)
- Empty legacy folders (docs/, src/, tests/, migrations/) at workspace root are ignored
- Updated .gitignore includes Cargo.lock tracking

## Known Issues

- The existing DOKUMENTATION.md at workspace root documents the old PowerShell-based turn-based Battleship game (German), not the MMO backend. It should be archived or ignored.
- The existing frontend files (index.html, app.js, style.css) implement a turn-based Battleship with polling, not the real-time 2D ship MMO. They are outside the MMO backend scope and will not be modified.
- src/ directory does not exist yet in ship-mmo-backend/ - will be created with P003.
- No .env.example yet - will be created with configuration tasks.
- GitHub repository https://github.com/emlegend/shipmmo is empty (just initialised). Local files are not yet committed/pushed; a previous commit/push was declined. Git identity (user.name/user.email) is not configured; developer must set a local per-repository identity before any commit. Do not automatically commit or push.
- TASKS.md checkboxes for P001, P002, P011 still show [ ] although Status says Completed; P078 lists itself as a dependency. Cosmetic inconsistencies, fix in a later small documentation correction.

## Next Action

After restart / new session: Read AGENT.md, TASKS.md, PROGRESS.md. Optionally read SECRETS_INSTRUCTIONS.md locally (never quote secret values, never commit it). Inspect repository state and verify progress against actual files. Recommended next task: P003 – Create minimal main.rs in ship-mmo-backend/src/main.rs that compiles successfully. Do not automatically implement it; wait for developer instruction.
