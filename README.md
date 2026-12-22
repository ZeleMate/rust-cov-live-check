# Rust Cov Live Check

Throwaway repo: live check for Rust coverage in ZeleMate/workflows

## Development

Toolchains: Rust 1.99.0 (pinned in `rust-toolchain.toml`), plus [uv](https://docs.astral.sh/uv/) (hooks).

```bash
uvx pre-commit install        # git hooks: formatting, gitleaks, workflow linting
```

See [AGENTS.md](AGENTS.md) for the build, lint and test commands.

## Docs

- [Setup checklist](docs/SETUP.md)
- [Architecture decisions](docs/decisions/)
- [Threat model](docs/THREAT_MODEL.md)
- [Security policy](SECURITY.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Changelog](CHANGELOG.md)

## Licence

MIT. See [LICENSE](LICENSE).

Live check note for non-Rust PR.
