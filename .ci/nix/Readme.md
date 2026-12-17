# openDuT Nix Configuration

This directory contains the Nixpkgs overlays, packages, NixOS modules, and host configurations for building openDuT systems (such as Raspberry Pi SD card images with EDGAR and CAN support).

For the rationale and tradeoffs behind these configurations, see [design decisions](doc/design-decisions.md).

## Structure

- `pkgs/` — Package definitions (`opendut-edgar`, `opendut-cannelloni`, and Raspberry Pi SD card image targets).
- `overlays/` — `overlays.opendut` exposing `pkgs.opendut.edgar` and `pkgs.opendut.cannelloni`.
- `modules/nixos/opendut/` — `nixosModules.opendut` providing options for EDGAR, CAN, and Raspberry Pi hardware/hats.
- `modules/nixos/opendut-pi-base/` — `nixosModules.opendut-pi-base` providing shared aarch64 SD-card defaults and importing `nixosModules.opendut`.
- `hosts/` — Reference NixOS host configurations (`opendut-pi-1`, `opendut-pi-2`, `opendut-pi-3`) and their shared access settings.

---

## Building the `opendut-pi-1` SD Card Image

By default, the Nix build fetches the pinned EDGAR distribution from the GitHub release. This works in pure builds and does not require local build artifacts.

To use a locally built EDGAR distribution instead, first build it for `aarch64`:

```bash
cargo ci edgar distribution --target aarch64-unknown-linux-gnu
```

Then, from the repository root, set `opendut.edgar.useReleaseFallback = false;` in the NixOS configuration and build the SD card image with `--impure` (required so Nix can read the git-ignored `target/` directory):

```bash
nix build --impure .#opendut-pi-1-sd-image
```

> **Overrides:**
> - **Custom tarball path:** Set `opendut.edgar.useReleaseFallback = false;` and run `OPENDUT_EDGAR_TARBALL=/path/to/opendut-edgar-aarch64-unknown-linux-gnu-....tar.gz nix build --impure .#opendut-pi-1-sd-image`.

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

## Raspberry Pi 5 with MCP2515

`opendut-pi-3` is the Pi 5 reference host with a Waveshare dual MCP2515 HAT.
It uses 16 MHz oscillators, GPIO 23 on SPI0.0 and GPIO 25 on SPI0.1, Classic
CAN at 250 kbit/s, and no automatic bus-off restart. Existing Pi 4 reference
hosts retain their 500 kbit/s / 100 ms restart defaults.

```bash
nix build .#packages.aarch64-linux.opendut-pi-3-sd-image
nix build .#checks.x86_64-linux.raspberry-pi --no-link
```

For a downstream Pi 5 configuration, import
`nixos-hardware.nixosModules.raspberry-pi-5` alongside the openDuT module and set:

```nix
opendut.raspberry-pi = {
  enable = true;
  board = "pi-5";
  can.waveshare = {
    enable = true;
    model = "mcp2515";
    bitrate = "250K";
    restartSec = "0";
  };
};
```

Pi 5 uses the same mainline `pkgs.linuxPackages` selection as Pi 4, overriding
the vendor kernel default in `nixos-hardware`. The hardware module selects the
mainline RP1 initrd modules (`rp1_pci`, `pinctrl-rp1`). This avoids compiling
the vendor kernel when the selected mainline kernel is available in the binary
cache; it does not guarantee that every image dependency is cached.
Pi 5 firmware uses the selected kernel's device trees, including its populated
RP1 bus, rather than vendor device trees. A small mainline-compatible SPI/CAN
overlay is applied at build time. The adapted firmware package is used by both
SD-image construction and live firmware activation; U-Boot retains this tree
with the generic extlinux loader. Pi-4-specific CMA and HDMI-audio workarounds
are not applied. UART is disabled in Pi 5 firmware to avoid spurious input
interrupting U-Boot.

Pi 5 MCP251xfd/SPI1 HAT support is explicitly rejected pending hardware
validation. Standalone `spi.enable` on Pi 5 adds the RP1 SPI0 controller and
pin configuration without adding CAN devices. It does not create spidev
devices; consumers must define their own SPI peripherals.

Vendor `mcp2515-can*` and `vc4-kms-v3d` firmware overlays are not enabled on
Pi 5: their targets and GPIO bindings do not match the mainline device tree.
SPI/CAN configuration is compiled into the staged tree, so do not add those
overlays manually. Accelerated HDMI/display configuration on Pi 5 is not
provided by this module; console/display behavior needs hardware verification.

Configuration checks cover both Pi 4 HAT models, Pi 5 MCP2515, standalone
SPI, unsupported combinations, rendered firmware settings, and both staged
Pi 5 revision DTBs, including Ethernet, RP1 clock symbols, SPI, CAN interrupts,
and phandle relationships. They do not
prove that an image boots or that CAN traffic works. Test on a spare SD card,
retain the previous OS as a rollback path, and verify Ethernet, SSH, RP1,
and both CAN ports before migration. No physical Pi 5 boot or CAN validation
has been performed for this configuration.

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
| `opendut.edgar.useReleaseFallback` | `bool` | Uses the pinned GitHub Release tarball instead of the local distribution in `target/ci/distribution/` (`true` by default; set to `false` to use a local distribution, requiring `--impure`). |
| `opendut.edgar.package` | `package` | The `opendut-edgar` package to install and run (`pkgs.opendut.edgar` by default). |
| `opendut.can.enable` | `bool` | Loads `can`, `vcan`, and `can_gw` (`max_hops=2`) kernel modules and installs `can-utils`. |
| `opendut.raspberry-pi.enable` | `bool` | Configures Raspberry Pi bootloader, firmware, U-Boot, and board-specific display settings. |
| `opendut.raspberry-pi.board` | `"pi-4"` \| `"pi-5"` \| `"pi-3"` | Target Raspberry Pi board model (Pi 3 remains unsupported); import the matching `nixos-hardware` module. |
| `opendut.raspberry-pi.can.waveshare.enable` | `bool` | Configures firmware overlays on Pi 4, staged mainline-compatible DTB nodes on Pi 5, and `systemd-networkd` CAN interfaces (`can-port0`, `can-port1` at 500K bitrate by default). |
| `opendut.raspberry-pi.can.waveshare.model` | `"mcp251xfd"` \| `"mcp2515"` | Waveshare CAN HAT model (`"mcp251xfd"` by default for the [2-CH CAN FD HAT](https://www.waveshare.com/wiki/2-CH_CAN_FD_HAT), `"mcp2515"` for the [2-CH CAN HAT](https://www.waveshare.com/wiki/2-CH_CAN_HAT)). |
| `opendut.raspberry-pi.can.waveshare.bitrate` | `string` | Classic CAN bitrate for both ports in networkd format (`"500K"` by default). |
| `opendut.raspberry-pi.can.waveshare.restartSec` | `string` | Bus-off recovery delay (`"100ms"` by default); `"0"` disables automatic restart. |
| `opendut.raspberry-pi.spi.enable` | `bool` | Enables the Pi 4 SPI overlay or stages the Pi 5 RP1 SPI0 controller; provides udev rules for `spidev0.0` when that device exists. |
