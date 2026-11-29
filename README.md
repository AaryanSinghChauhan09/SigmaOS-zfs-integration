# SigmaOS-zfs-integration

SigmaOS component: **zfs-integration** — see docs/FUTURE_PLAN_DISTROS.md in the main
SigmaOS repository for rationale.

## Structure

- `src/lib.rs` — library implementation
- `src/main.rs` — CLI entry point
- `docs/` — architecture, principles, testing, security docs

## License

GPL-3.0-or-later
## Documentation

Wiki documentation is available in the SigmaOS Wiki Staging repository:

- [SigmaOS Wiki Staging](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging#SigmaOS-zfs-integration) - Full Wiki documentation for all SigmaOS components


## Commands

```sh
usage: sigmaos-zfs-integration <command> [args]
commands:
  add <name> <kind> [mountpoint] [compression] [snapshots on|off] [retention N]
  remove <name>
  list
  snapshots                datasets with snapshots enabled
  pool <prefix>            datasets under a pool prefix (e.g. tank/)
  validate
  path                     state file path
```

Run `sigmaos-zfs-integration --help` (or with no arguments) for usage.

## See Also

Related SigmaOS **sigmaos** repositories:

- [SigmaOS-aether](../SigmaOS-aether/README.md) — SigmaOS-aether
- [SigmaOS-aether.nvim](../SigmaOS-aether.nvim/README.md) — SigmaOS-aether.nvim
- [SigmaOS-amiga-screensaver](../SigmaOS-amiga-screensaver/README.md) — SigmaOS-amiga-screensaver
- [SigmaOS-app-env](../SigmaOS-app-env/README.md) — SigmaOS-app-env
- [SigmaOS-archs](../SigmaOS-archs/README.md) — SigmaOS-archs
