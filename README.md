# SigmaOS-pacstrap

Install packages to new system during installation.

## Description

SigmaOS component for installing packages to a new Arch Linux system during installation. Provides CLI commands to manage target directory and package list.

## Features

- Target directory management
- Package list management
- JSON persistence at `$XDG_STATE_HOME/sigmaos/pacstrap.json`

## Usage

```bash
# Create pacstrap target
sigmaos-pacstrap create /mnt

# Add package
sigmaos-pacstrap add base

# List packages
sigmaos-pacstrap list
```

## Commands

- `create <target>` - Create a pacstrap target directory
- `add <package>` - Add a package to install
- `list` - List configured packages
- `path` - Show state file path

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-chroot](https://github.com/AaryanSinghChauhan09/SigmaOS-chroot) — Faithful port of the GNU coreutils chroot(1) support core:
- [SigmaOS-arch-install-scripts](https://github.com/AaryanSinghChauhan09/SigmaOS-arch-install-scripts) — Arch install scripts port — guided install planning
- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman) — Universal Pacman wrapper for SigmaOS. Delegates to the system's pacman while tracking installs in the SigmaOS solver DB. Supports install, remove, and search actions. Generates /etc/pacman.d/sigmaos.conf with core/extra mirrors if needed.
