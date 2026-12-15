# openDuT Nix Configuration

This directory contains the Nixpkgs overlays, packages, NixOS modules, and host configurations for building openDuT systems (such as Raspberry Pi SD card images with EDGAR and CAN support).

For the rationale and tradeoffs behind these configurations, see [design decisions](doc/design-decisions.md).

## Structure

- `pkgs/` — Package definitions (`opendut-edgar`, `opendut-cannelloni`, and Raspberry Pi SD card image targets).
- `overlays/` — `overlays.opendut` exposing `pkgs.opendut.edgar` and `pkgs.opendut.cannelloni`.
- `modules/nixos/opendut/` — `nixosModules.opendut` providing options for EDGAR, CAN, and Raspberry Pi hardware/hats.
- `modules/nixos/opendut-pi-base/` — `nixosModules.opendut-pi-base` providing shared aarch64 SD-card defaults and importing `nixosModules.opendut`.
- `hosts/` — Reference NixOS host configurations (`opendut-pi-1`, `opendut-pi-2`) and their shared access settings.

---

## Building the `opendut-pi-1` SD Card Image

By default, the Nix build embeds the locally built EDGAR distribution (`target/ci/distribution/aarch64-unknown-linux-gnu/opendut-edgar-aarch64-unknown-linux-gnu-<version>.tar.gz`, where `<version>` is read from `workspace.package.version` in `Cargo.toml`).

First, build (or download) the `aarch64` EDGAR distribution:

```bash
cargo ci edgar distribution --target aarch64-unknown-linux-gnu
```

Then, from the repository root, build the SD card image for `opendut-pi-1` (`--impure` is required so Nix can read the git-ignored `target/` directory):

```bash
nix build --impure .#opendut-pi-1-sd-image
```

> **Overrides & Release Fallback:**
> - **Custom tarball path:** `OPENDUT_EDGAR_TARBALL=/path/to/opendut-edgar-aarch64-unknown-linux-gnu-....tar.gz nix build --impure .#opendut-pi-1-sd-image`
> - **GitHub Release fallback:** Set `OPENDUT_EDGAR_USE_RELEASE=1 nix build --impure .#opendut-pi-1-sd-image` (or set `opendut.edgar.useReleaseFallback = true;` in the NixOS configuration, which also works in pure mode without `--impure`).

> **Note (Cross-Compilation on `x86_64-linux`):**  
> Because the Raspberry Pi target is `aarch64-linux`, building on an `x86_64-linux` host requires `aarch64-linux` emulation (e.g. via `boot.binfmt.emulatedSystems = [ "aarch64-linux" ];` on NixOS) or a remote `aarch64-linux` builder.

The Waveshare CAN interfaces use stable names instead of probe-order `can0` and `can1`. `can-port0` is SPI0.0 on both HATs; `can-port1` is SPI1.0 on the CAN FD HAT and SPI0.1 on the MCP2515 HAT. Update existing EDGAR peer configurations to use these names after upgrading, and verify the mapping on the device with `ip -details link`.

Once built, the uncompressed image is located inside `./result/sd-image/`:

```bash
ls -lh result/sd-image/
```

### Flashing to an SD Card

Replace `/dev/sdX` with your target SD card block device:

```bash
sudo dd if=$(echo result/sd-image/*.img) of=/dev/sdX bs=4M status=progress conv=fsync
sudo eject /dev/sdX
```

> **Note:** Desktop environments (`udisks2`) may automatically mount the partitions as soon as `dd` finishes. Always run `sudo eject /dev/sdX` (or `udisksctl power-off -b /dev/sdX`) before removing the SD card so any auto-mounted partitions are cleanly unmounted and flushed.

---

## Minimal Example: Creating Your Own Raspberry Pi Image

You can use `nixosModules.opendut-pi-base` in your own `flake.nix` to build a custom Raspberry Pi SD card image. The base imports the openDuT modules and overlay, assumes an aarch64 ext4 root filesystem labelled `NIXOS_SD`, and enables SSH, but does **not** configure accounts or authorized keys. Each derived configuration must provide its own administrator access before booting. The existing inventory hosts use the keys in `hosts/access.nix`; these are not part of the reusable base.

```nix
{
  description = "Custom openDuT Raspberry Pi Image";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    nixos-hardware = {
      url = "github:NixOS/nixos-hardware";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    opendut = {
      url = "github:eclipse-opendut/opendut";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, nixos-hardware, opendut, ... }:
    let
      system = "aarch64-linux";
    in
    {
      nixosConfigurations.my-opendut-pi = nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [
          nixos-hardware.nixosModules.raspberry-pi-4
          opendut.nixosModules.opendut-pi-base
          ({ modulesPath, ... }: {
            imports = [
              (modulesPath + "/installer/sd-card/sd-image-aarch64.nix")
            ];

            system.stateVersion = "26.11";
            networking.hostName = "my-opendut-pi";

            opendut = {
              edgar.enable = true;
              raspberry-pi = {
                enable = true;
                board = "pi-4";
                can.waveshare = {
                  enable = true;
                  model = "mcp251xfd";
                };
              };
            };

            # SD card image settings
            sdImage.compressImage = false;
            sdImage.firmwareSize = 128;

            # Minimal access setup
            services.openssh.enable = true;
            users.users.root.openssh.authorizedKeys.keys = [
              "ssh-ed25519 AAAA... your-key"
            ];
          })
        ];
      };

      packages.${system}.my-opendut-pi-sd-image =
        self.nixosConfigurations.my-opendut-pi.config.system.build.sdImage;
    };
}
```

Build the custom image with a local EDGAR distribution available at the path described above:

```bash
nix build --impure .#packages.aarch64-linux.my-opendut-pi-sd-image
```

---

## Available Module Options (`nixosModules.opendut`)

| Option | Type | Description |
|---|---|---|
| `opendut.edgar.enable` | `bool` | Enables the `opendut-edgar` systemd service (starts when `/etc/opendut/edgar.toml` exists), installs `opendut-edgar` and `opendut-cannelloni`, and enables `opendut.can.enable` by default. |
| `opendut.edgar.useReleaseFallback` | `bool` | Uses the pinned GitHub Release tarball instead of the local distribution in `target/ci/distribution/` (`false` by default). |
| `opendut.edgar.package` | `package` | The `opendut-edgar` package to install and run (`pkgs.opendut.edgar` by default). |
| `opendut.can.enable` | `bool` | Loads `can`, `vcan`, and `can_gw` (`max_hops=2`) kernel modules and installs `can-utils`. |
| `opendut.raspberry-pi.enable` | `bool` | Configures Raspberry Pi bootloader, firmware, U-Boot, and VC4 CMA settings. |
| `opendut.raspberry-pi.board` | `"pi-4"` \| `"pi-3"` | Target Raspberry Pi board model (`pi-4` supported). |
| `opendut.raspberry-pi.can.waveshare.enable` | `bool` | Configures device tree overlays and `systemd-networkd` interfaces (`can-port0`, `can-port1` at 500K bitrate) for the Waveshare 2-CH CAN HAT. |
| `opendut.raspberry-pi.can.waveshare.model` | `"mcp251xfd"` \| `"mcp2515"` | Waveshare CAN HAT model (`"mcp251xfd"` by default for the [2-CH CAN FD HAT](https://www.waveshare.com/wiki/2-CH_CAN_FD_HAT), `"mcp2515"` for the [2-CH CAN HAT](https://www.waveshare.com/wiki/2-CH_CAN_HAT)). |
| `opendut.raspberry-pi.spi.enable` | `bool` | Enables SPI device tree overlay and udev rules for `spidev0.0`. |
