# AGENTS.md; audiobook-core

<!-- gen-agents-md v1 managed: begin (regenerate with scripts/gen-agents-md.py) -->
Generated 2026-12-09 from engineering-standards/estate.yml.

**What this is**: Audiobook domain model over id3-core + mp4-core. Published 2026-10-21 (by concurrent work); the crates list below was added the same day so the audit stops reading it as unclaimed.

| Registry | |
|---|---|
| area | data |
| status | support |
| crates.io | `audiobook-core` |
| site | https://audiobook-core.wyattau.com/ |
| docs tier | k |

**Canon**: validation ladder and invariants live in engineering-standards/
AGENTS.md; fleet rules in ~/.config/opencode/instructions/; key pattern
in the estate-keys skill. Dogfood before writing: `gh search code --owner WyattAu`.
<!-- gen-agents-md v1 managed: end -->

<!-- hand-authored: preserved on regeneration -->
## Hard rules

- (repo-specific rules; what would break if an agent ignored them?)

## Known traps

- (lessons that cost real debugging time)
<!-- end hand-authored -->
## Where the truth lives

| Concern | File |
|---|---|
| Workspace manifest | `Cargo.toml` |
| Supply-chain policy | `deny.toml` |
| Pattern adoption record | `PATTERN_ADOPTION.md` |
| Security policy | `SECURITY.md` |
| Supply-chain audits | `supply-chain/` |
| Implementation | `src/` |
| Test suite | `tests/` |
| History | `CHANGELOG.md` |
