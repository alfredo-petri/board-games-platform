# Board games platform

> Working title. The project is in its design phase: there is no playable build yet.

A platform to create, play and share board games. Describe an idea, try it against a bot, invite a friend and replay the best moments, with or without writing code.

## Status

| Area | State |
| --- | --- |
| Principles, guides and specs | Written, evolving with the project |
| Continuous integration | Documentation, script and workflow checks |
| Packaging and promotion | Technical rehearsal only: nothing is published or deployed |
| Platform, SDK and games | Not started |

The planned stack is Rust on the server and TypeScript on the client. See the [foundation spec](specs/000-fundacao.md) and the [pilot spec](specs/001-piloto.md), still under review, for what comes next. Internal documents are written in Portuguese.

## Commands

Requires Node.js 26 or later. There is nothing to install yet.

```sh
pnpm docs:check     # links, index and size of the documents
pnpm test:tooling   # tests of the repository scripts
```

Both run on GitHub Actions for every pull request. The `private` submodule is optional: no command or check needs it.

On a shared Linux host, run heavy commands through `scripts/limited.sh`, which allows one at a time and caps CPU and memory.

Contributors and coding agents start at [AGENTS.md](AGENTS.md).
