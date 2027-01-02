# Board games platform

> Working title. The project is in its design phase: there is no playable build yet.

A platform to create, play and share board games. Describe an idea, try it against a bot, invite a friend and replay the best moments, with or without writing code.

## Status

| Area | State |
| --- | --- |
| Principles, guides and specs | Written, evolving with the project |
| Continuous integration | Documentation, scripts, workflows, Rust crates, web client and PostgreSQL; the browser only on `main` |
| Packaging and promotion | Technical rehearsal only: nothing is published or deployed |
| Example session, a technical slice from browser to database | Implemented; its browser tests first run after the merge. Not a game, and not fit for a public environment |
| Pilot visits: single-use invites, a nickname without an account, expiry, revocation and erasure | Implemented for synthetic data only and off by default; accounts and reviewers do not exist yet |
| Platform, SDK and games | Not started |

The stack is Rust on the server and TypeScript on the client. See the [foundation spec](specs/000-fundacao.md) and the [pilot spec](specs/001-piloto.md), accepted as the technical base, for what comes next. Internal documents are written in Portuguese.

## Commands

The repository scripts require Node.js 26 or later and nothing else. The web client also needs `pnpm install`.

```sh
pnpm docs:check     # links, index and size of the documents
pnpm test:tooling   # tests of the repository scripts
pnpm web:lint       # lint and format of the web client
pnpm web:types      # types of the web client
pnpm web:test       # tests of the web client
pnpm web:build      # build of the web client
pnpm web:e2e        # browser tests, with the API built and the database migrated
```

The server needs the Rust toolchain in `rust-toolchain.toml` and a PostgreSQL database named in `DATABASE_URL`. See `.env.example` for every variable; the commands read the environment, not the file.

```sh
cargo run --package api -- migrate   # applies the missing migrations, never done by the server
cargo run --package api -- serve     # the API, on 127.0.0.1:3000 by default
cargo run --package api -- access issue   # an invite to a visit, only with IDENTITY_MODE=synthetic
pnpm --filter web dev                # the web client, which forwards /api and /health to the API
```

GitHub Actions runs the checks for every pull request, except `web:e2e`, which runs only on `main`. The `private` submodule is optional: no command or check needs it.

On a shared Linux host, run heavy commands through `scripts/limited.sh`, which allows one at a time and caps CPU and memory.

Contributors and coding agents start at [AGENTS.md](AGENTS.md).
