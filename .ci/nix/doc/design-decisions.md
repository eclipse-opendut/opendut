# NixOS design decisions

This document summarizes the Nix-related decisions behind the current configuration. For build and usage instructions,
see the [Nix README](../Readme.md).

## Summary

- Added Nix packages, overlays, NixOS modules, and Raspberry Pi SD-card images
  for openDuT EDGAR.
- Chose the mainline kernel and adjusted Raspberry Pi display and filesystem
  settings for the hardware and boot issues encountered.
- Added Waveshare MCP2515 support alongside the MCP2518FD-based CAN FD HAT,
  then replaced probe-order interface names with stable port names.
- Changed EDGAR packaging to prefer the locally built distribution, with an
  explicitly selected, hash-pinned release fallback.
- Removed unnecessary system settings and the shared password hash; separated
  reusable Pi defaults from the reference hosts' access configuration.
- Restricted flake package outputs to the supported Linux systems.

## Reusable Pi base and host inventory

Expose `nixosModules.opendut-pi-base` as a reusable module rather than
duplicating the shared configuration for each user group. It imports the
openDuT modules and overlay and provides defaults for an aarch64 SD-card
system, networking, Nix settings, and common tools. The root filesystem defaults
to ext4 with the label `NIXOS_SD`; derived configurations can override it.

Hostnames, `system.stateVersion`, hardware selection, and user access belong to
derived configurations. The base enables SSH by default but defines no users or
authorized keys. The existing inventory hosts retain their shared keys in
[`hosts/access.nix`](../hosts/access.nix), including root access, to preserve
access to those devices. Images for other groups must provide their own access
configuration rather than reuse these keys. The former shared password hash was
removed.

The reference inventory selects Raspberry Pi 4 and enables EDGAR; `opendut-pi-1`
uses the CAN FD HAT and `opendut-pi-2` uses the MCP2515 HAT. Raspberry Pi 3 is
listed as an option but is explicitly unsupported by the current module.

## EDGAR packaging and setup

Package the existing EDGAR distribution rather than build EDGAR and all of its
runtime dependencies from source in Nix. By default, the package reads the
workspace version from `Cargo.toml` and expects the corresponding local
architecture-specific distribution under `target/ci/distribution/`. A custom
path can be supplied with `OPENDUT_EDGAR_TARBALL`. Accessing local, git-ignored
artifacts requires `--impure`; the image therefore depends on the selected
artifact, not only on the flake inputs.

This allows an image to be built from an EDGAR distribution before that
distribution has been published. Alternatively, selecting
`opendut.edgar.useReleaseFallback` uses a version and per-architecture hashes
pinned in the package, allowing a pure build. Selecting the fallback via
`OPENDUT_EDGAR_USE_RELEASE` instead requires `--impure`. The fallback pins must
be updated deliberately; it does not automatically track the workspace version.
Cannelloni is packaged separately from a versioned, hash-pinned release.

The NixOS module provides an EDGAR service which starts only when
`/etc/opendut/edgar.toml` exists. Device registration remains a manual
post-boot step. Validate managed setup and service startup after reboot on a
fresh image: the setup command also makes conventional Linux installation and
systemd changes, while NixOS manages the service declaratively. The existing
release workflow does not yet build or publish a NixOS image.

## Raspberry Pi boot and display

Use the mainline `pkgs.linuxPackages` kernel to benefit from cached packages,
with Raspberry Pi firmware, U-Boot, and the generic extlinux loader. The
reference SD-card images are uncompressed and allocate 128 MiB for firmware.
Building the aarch64 image from x86_64 requires emulation or an aarch64 builder.

The `vc4-kms-v3d` overlay uses 384 MiB of CMA because the default allocation can
conflict with U-Boot's initrd and device tree placement. HDMI audio is disabled:
the vendor device tree's audio DMA dependency has no driver in the selected
mainline kernel, which otherwise prevents HDMI initialization. This restores
video at the cost of HDMI audio; revisit the workaround if kernel support
changes.

Enable `fsck.repair=yes` so recoverable filesystem errors do not require
interactive repair during boot. This can automatically modify an inconsistent
filesystem and is not a substitute for cleanly ejecting the SD card after
flashing.

## CAN hardware and interface names

Apply the appropriate firmware device-tree overlays for the selected Waveshare
HAT and configure both interfaces in classic CAN mode at 500 kbit/s using
systemd-networkd. The CAN module loads the required kernel modules and
configures `can_gw` with `max_hops=2`.

Use udev rules matching the SPI device and chip select to name the ports
`can-port0` and `can-port1`. The kernel assigns names such as `can0` in probe
order; trying to rename to those same names can race with the kernel. Stable,
distinct names avoid that collision, but existing EDGAR peer configurations
using `can0` or `can1` must be updated.

| Port | CAN FD HAT (MCP2518FD) | CAN HAT (MCP2515) |
|---|---|---|
| `can-port0` | SPI0.0 | SPI0.0 |
| `can-port1` | SPI1.0 | SPI0.1 |

Verify the mapping and names on the target hardware across reboots; successful
Nix evaluation alone does not establish hardware behavior.

## Supported package outputs

Expose EDGAR, Cannelloni, and the SD-card image packages only for
`x86_64-linux` and `aarch64-linux`: the packaged binaries target Linux and have
architecture-specific sources. The development shell and formatter remain
separate from this package restriction.
