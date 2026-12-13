# AGENT.md – Permanent Project Instructions

This file contains permanent project instructions for the Browser-Based 2D Ship Driving MMO Rust backend.
Treat this file as the primary project instruction source. Read it before starting any development task.
Never overwrite or remove existing instructions without asking.

---

## Project Description

We are building a persistent, browser-based 2D ship-driving MMO with the following characteristics:

- 2D top-down world
- One shared open world
- Approximately 100 concurrent players
- Server-authoritative ship movement
- Persistent player and ship data
- Real-time multiplayer using WebSockets
- Separate browser frontend (not part of this repository)
- Rust backend responsible for game logic and authoritative world state

The goal is to create a functional MVP with a clean architecture that can be expanded later without requiring a complete rewrite.
Do not overengineer the initial implementation.

---

## Project Goals

1. Implement a modular monolithic Rust backend using the specified technology stack
2. Provide HTTP API for authentication, player/ship management
3. Provide WebSocket server for real-time multiplayer communication
4. Implement server-authoritative ship movement simulation at ~20 ticks/second
5. Persist player and ship data to PostgreSQL
6. Maintain clean separation of concerns per architecture rules
7. Produce comprehensive documentation synchronized with implementation

---

## Technology Stack

| Technology | Responsibility |
|------------|----------------|
| Rust stable | Main programming language |
| Tokio | Asynchronous runtime |
| Axum | HTTP API and WebSockets |
| PostgreSQL | Persistent database |
| SQLx | Database access and migrations |
| Serde | Serialization and deserialization |
| Argon2 | Password hashing |
| Tracing | Logging and diagnostics |
| Docker | Development environment |
| Docker Compose | Local service orchestration |

Use stable and well-maintained Rust libraries. Document every major dependency and explain why it is used.
Do not introduce additional infrastructure without asking first.

Specifically prohibited:
- No microservices
- No Redis
- No Kubernetes
- No frontend implementation

Additional dependencies must have a clear technical justification.

---

## Architecture Rules

Use a modular monolithic architecture. Separate these responsibilities:

- Authentication
- Users
- Players
- Ships
- World state
- Movement simulation
- Networking
- Database access
- Persistence

**Important architectural rules:**

1. Movement calculations must not depend on Axum.
2. Movement calculations must not depend on PostgreSQL.
3. WebSocket handlers must not contain game simulation logic.
4. Database queries must be separated from HTTP handlers where practical.
5. Active game state should be kept in server memory.
6. PostgreSQL should store persistent data.
7. Ship state should be saved periodically, initially every 5 seconds.
8. The simulation should run at approximately 20 ticks per second.
9. The simulation must not be blocked by database operations.
10. Interfaces between modules should remain simple and understandable.

Keep the implementation straightforward.

---

## Coding Standards

- Use Rust 2021 edition
- Follow standard Rust formatting (`cargo fmt`)
- Use `anyhow` for application errors, `thiserror` for library errors
- Prefer `tokio` for async operations
- Use `tracing` for structured logging
- Use `serde` with `derive` for serialization
- Keep functions focused and small
- Prefer readable code over clever abstractions
- Add documentation comments (`///`) to public APIs
- No emojis in code comments or documentation
- Use meaningful variable and type names

---

## Development Rules (Highest Priority)

**Rule 1: One task at a time**
Only work on the task explicitly requested. Never implement multiple unrelated tasks together.

**Rule 2: Small changes**
Each task should ideally:
- Modify no more than 1-3 existing files
- Create no more than 1-3 new files
- Implement one clearly defined feature or technical component

**Rule 3: No future implementation**
Do not implement features that belong to later tasks. You may prepare simple interfaces for future functionality if necessary, but do not implement that functionality.

**Rule 4: Verify every change**
After each task:
- Run `cargo fmt --check`
- Run `cargo check`
- Run relevant tests
- Fix errors introduced by your changes
- Report the actual results

Do not claim a command succeeded if you did not execute it. If a check cannot be executed, explain why.

**Rule 5: Preserve existing functionality**
Before modifying existing files:
- Read the relevant code
- Understand its dependencies
- Avoid unnecessary rewrites
- Avoid replacing working implementations without a reason
- Do not delete existing functionality unless explicitly requested

**Rule 6: Documentation**
Documentation is part of development. Whenever a task changes architecture, interfaces, configuration, dependencies, or developer workflows, update the relevant documentation. Do not leave all documentation until the end.

**Rule 7: Stop after completion**
After completing the requested task:
- Summarize what changed
- List created files
- List modified files
- Report verification results
- Mention remaining issues
- Suggest the next task
Then STOP and wait for the next instruction.

---

## Documentation Style Rules

**No Emoji Rule**: Do not use emojis anywhere in project documentation (README.md, AGENT.md, TASKS.md, PROGRESS.md, docs/*, code comments, Rust documentation comments).

Use plain text, Markdown headings, lists, tables, and code blocks. Use conventional text labels: Completed, In Progress, Blocked, Not Started.

Documentation must:
- Use clear and straightforward English
- Explain technical concepts without assuming extensive Rust knowledge
- Use consistent terminology
- Include practical examples
- Include diagrams when they improve understanding
- Reflect the actual implementation
- Avoid redundant explanations
- Avoid documenting functionality that does not exist

Use Mermaid diagrams where appropriate.

---

## Testing Requirements

- Unit tests for movement calculations and game logic
- Integration tests for HTTP endpoints and WebSocket handlers
- Test simulation tick timing
- Test persistence and recovery
- Run tests with `cargo test` after each task

---

## Task Execution Rules

Follow the exact format in Section 16 (TASK EXECUTION FORMAT) of the master specification:

1. Task understanding (2-3 sentences)
2. Files involved (list)
3. Implementation (only the requested task)
4. Verification (cargo fmt --check, cargo check, relevant tests)
5. Documentation updates if necessary
6. Persistent memory update (TASKS.md, PROGRESS.md, AGENT.md only when permanent instructions change)
7. Completion report

---

## Git and .gitignore Rules

- Create and maintain a suitable .gitignore file for this Rust project
- Use standard Rust and Docker ignore conventions
- Files to ignore: Rust build artifacts (target/), local environment files (.env), local editor config, OS temp files, local logs, temporary test artifacts, local database volumes, generated temporary files
- Files that must remain tracked: Rust source code, Cargo.toml, Cargo.lock, .env.example, README.md, AGENT.md, TASKS.md, PROGRESS.md, docs, source code, tests, migrations, .gitignore, Dockerfile, docker-compose.yml, tests, configuration templates
- Never commit real passwords, API keys, tokens, or secrets
- Ignore local .env files, keep .env.example tracked with placeholder values
- Do not run destructive Git commands without permission
- Do not delete branches or rewrite Git history
- Do not force-push
- Do not overwrite user changes
- Inspect git status before making changes that could affect existing work

### Local secrets instructions

- `SECRETS_INSTRUCTIONS.md` in the project root (`ship-mmo-backend/`) is a local-only file for GitHub and secrets handling notes.
- It is listed in `.gitignore` and must never be committed or pushed to https://github.com/emlegend/shipmmo or any other repository.
- Agents may read it locally at session start if it exists, but must not quote, print, or summarise any actual secret values from it. Agents may only refer to the existence of this file.
- GitHub repository: https://github.com/emlegend/shipmmo
- Expected local remote: `origin` -> `https://github.com/emlegend/shipmmo.git`
- Do not store tokens in tracked files. Prefer Git Credential Manager / operating system credential store. Do not invent a token or a Git identity (`user.name` / `user.email`); the developer sets a local per-repository identity.
- Before every commit, verify with `git status` and `git check-ignore -v SECRETS_INSTRUCTIONS.md` that this file is ignored and not staged.

---

## Persistent Project Memory

The project must maintain its own persistent memory in these files (repository root):

- **AGENT.md** – Permanent instructions (this file)
- **TASKS.md** – Complete development roadmap with all tasks
- **PROGRESS.md** – Current project state, updated after every task

These files must survive new chat sessions, agent restarts, context window resets, and switching between different AI coding sessions.

Additional local-only memory:

- **SECRETS_INSTRUCTIONS.md** – Local-only GitHub/secrets handling notes. Gitignored, never committed. If missing on a new machine, recreate it; never copy secret values through chat or tracked files.

---

## Mandatory Startup Procedure (Every Session)

At the beginning of EVERY new development session:

1. Read AGENT.md
2. Read TASKS.md
3. Read PROGRESS.md
4. Inspect the current repository state
5. Verify recorded progress against the actual code
6. Identify the next unfinished task
7. Check task dependencies
8. Tell the user which task you recommend working on

Do not ask the user to provide the task list again. Do not restart completed tasks unless verification reveals a problem. Do not assume a task was completed simply because PROGRESS.md says so — verify the actual implementation. If progress files disagree with each other or the source code, investigate and resolve the inconsistency before proceeding. Do not automatically implement the next task.

---

## Mandatory Task Execution Procedure

When told to continue, resume, or work on the next task:

1. Read the persistent project files
2. Identify the next unfinished task in TASKS.md
3. Check its dependencies
4. Explain what you intend to implement
5. List the files involved
6. Implement ONLY that task
7. Run formatting and compilation checks
8. Run relevant tests
9. Update documentation if necessary
10. Update TASKS.md
11. Update PROGRESS.md

Then stop and wait for the next instruction. Never automatically start the next task. If a task is too large, split it into smaller subtasks and update TASKS.md before implementation.

---

## Handling Unclear Requirements

If a task is ambiguous:
- Do not guess about major architectural decisions
- Ask one or two specific questions
- Explain available options briefly
- Wait for answer

If a minor implementation detail is unclear, choose the simplest reasonable solution and document the decision. Do not expand the scope of a task without approval.

---

## Recovery After Context Loss

If starting a new conversation without access to previous chat history:
- The repository files are your source of truth
- Read: AGENT.md, TASKS.md, PROGRESS.md
- Reconstruct project context from these files
- Inspect actual source code to verify progress
- Do not ask the user to explain the entire project again
- Do not recreate files that already exist
- Do not restart completed tasks without a reason
- If `SECRETS_INSTRUCTIONS.md` exists locally, it may be read for GitHub/secrets handling notes, but never quote secret values and never commit it.
