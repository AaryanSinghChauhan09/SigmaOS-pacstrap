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

## See Also

- [SigmaOS-arch-chroot](https://github.com/AaryanSinghChauhan09/SigmaOS-chroot)
- [SigmaOS-arch-installer](https://github.com/AaryanSinghChauhan09/SigmaOS-arch-install-scripts)
- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman)
