# SigmaOS-jails

**Jails — lightweight process, filesystem, and capability isolation**

Part of [SigmaOS](https://github.com/AaryanSinghChauhan09/Sigma).

## Features
- Isolated rootfs jail definitions with read-only or writable mount policies
- Least-privilege capability sets and network isolation modes (`None`, `LoopbackOnly`, `Bridged`)
- Deterministic resource limits (memory cap, PID cap, CPU shares)
- Lifecycle state machine (`Stopped` → `Running` → `Stopped`) with validation

## Usage
```bash
sigma-jail --help
```

## Documentation
- [SigmaOS Wiki](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging/blob/master/SigmaOS-jails.md)

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **security** repositories:

- [SigmaOS-recovery-system](https://github.com/AaryanSinghChauhan09/SigmaOS-recovery-system) — System recovery and rollback system
- [SigmaOS-rollback](https://github.com/AaryanSinghChauhan09/SigmaOS-rollback) — System rollback: BTRFS snapshot management, pre-update snapshots, restore on failure
- [SigmaOS-zfs-integration](https://github.com/AaryanSinghChauhan09/SigmaOS-zfs-integration) — ZFS dataset and snapshot manager — add/remove datasets, snapshot targets, per-pool views, retention validation
- [SigmaOS-pkg-core](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-core) — Package format core — name/version validation, dependency parsing, version-constraint matching

## License
GPL-3.0-or-later
