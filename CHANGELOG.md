# Changelog

## [0.2.0] - 2026-02-26

### Features

- **TCP health checks** — new `tcp` check type using `TcpStream::connect` for services like Redis and Postgres that don't expose HTTP endpoints
- **URL scheme validation** — `url` health checks reject non-HTTP/HTTPS schemes at config parse time with a clear error
- **Health check mutual exclusivity** — exactly one of `cmd`, `url`, or `tcp` must be set per health check; ambiguous configs are now rejected at parse time
- **Health check error surfacing** — on failure, prints service name, check type, target, and specific reason (exit code + stderr for cmd, HTTP status for url, connection error for tcp)
- **Process manager abstraction** — new `[dev.runner]` config block with `type = "mprocs" | "shell" | "none"`, replacing the hardcoded mprocs dependency for the `dev` command
  - `shell` runs an arbitrary command via `sh -c`
  - `none` blocks on Ctrl+C (like `infra`) for manual workflows
  - Omitting `[dev.runner]` infers mprocs for backward compatibility

## [0.1.0] - 2026-02-26

Initial release.

### Features

- Config-driven dev environment orchestrator via `devforge.toml`
- Docker Compose lifecycle management (up/down)
- Health checks: command-based (exit code) and URL-based (HTTP GET)
- Pre-launch hooks with conditional execution
- mprocs TUI integration
- Custom command definitions
- `.env` file loading and required tool checks
- `dev`, `infra`, and custom subcommands

[0.2.0]: https://github.com/thesandybridge/devforge/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/thesandybridge/devforge/releases/tag/v0.1.0
