# SigmaOS-jails

**SigmaOS Jails — lightweight process, filesystem, and capability isolation**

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

- [SigmaOS-recovery-system](https://github.com/AaryanSinghChauhan09/SigmaOS-recovery-system) — SigmaOS snapshot & recovery manager
- [SigmaOS-rollback](https://github.com/AaryanSinghChauhan09/SigmaOS-rollback) — SigmaOS atomic transaction rollback
- [SigmaOS-zfs-integration](https://github.com/AaryanSinghChauhan09/SigmaOS-zfs-integration) — SigmaOS ZFS dataset & snapshot integration
- [SigmaOS-pkg-core](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-core) — SigmaOS core package manager

## License
GPL-3.0-or-later
