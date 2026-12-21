# Changelog

## Unreleased

### Added

- Add CONTRIBUTING.md (2026-12-02, `e3a654c`)
- Add SECURITY.md (2026-12-02, `946f0a8`)
- Add docs directory (2026-12-02, `fc25f4b`)
- Add CHANGELOG.md (2026-12-02, `f254f59`)
- wire real CLI backed by component library (2026-11-29, `15355df`)
- Implement ZFS integration: dataset inventory, snapshot policy, scrub scheduling (2026-11-24, `e590afa`)
- Add Wiki documentation link to README (2026-11-24, `55a10ea`)
- Add AGENTS.md and COMPONENT.tomL (2026-11-23, `77b6715`)
- Add COMPONENT.toml manifest and sigmaos interconnect helper (2026-11-22, `f0f5f6c`)

### Fixed

- Fix state paths per XDG/FHS: .local/state for mutable state, expand ~ paths (2026-12-07, `fb10188`)

### Changed

- cover zfs state — dataset validation, snapshot/pool queries, scrub refs (2026-11-26, `c9890c5`)
- tools-sigmaos v2.1: dual manifest dep parsing + check command (2026-11-24, `a2ae3ef`)
- Upgrade tools-sigmaos.sh to v2 with interconnect commands (2026-11-24, `bb9fab4`)
- Initial SigmaOS component scaffold: zfs-integration (2026-11-22, `c9cbcc2`)
