{ pkgs, inputs }:

let
  inherit (inputs.nixpkgs) lib;
  pi4Fd = inputs.self.nixosConfigurations.opendut-pi-1.config;
  pi4Classic = inputs.self.nixosConfigurations.opendut-pi-2.config;
  pi5Host = inputs.self.nixosConfigurations.opendut-pi-3;
  pi5 = pi5Host.config;
  pi5Spi =
    (pi5Host.extendModules {
      modules = [ { opendut.raspberry-pi.spi.enable = true; } ];
    }).config;
  pi5Fd =
    (pi5Host.extendModules {
      modules = [ { opendut.raspberry-pi.can.waveshare.model = lib.mkForce "mcp251xfd"; } ];
    }).config;
  pi5SpiOnly =
    (pi5Host.extendModules {
      modules = [
        {
          opendut.raspberry-pi.spi.enable = true;
          opendut.raspberry-pi.can.waveshare.enable = lib.mkForce false;
        }
      ];
    }).config;
  pi4Spi =
    (inputs.self.nixosConfigurations.opendut-pi-1.extendModules {
      modules = [ { opendut.raspberry-pi.spi.enable = true; } ];
    }).config;
  pi3 =
    (pi5Host.extendModules {
      modules = [ { opendut.raspberry-pi.board = lib.mkForce "pi-3"; } ];
    }).config;
  valid = config: lib.all (entry: entry.assertion) config.assertions;
  mcp2515Overlays = [
    {
      mcp2515-can0 = {
        oscillator = 16000000;
        interrupt = 23;
      };
    }
    {
      mcp2515-can1 = {
        oscillator = 16000000;
        interrupt = 25;
      };
    }
  ];
  canPorts =
    config:
    map (name: config.systemd.network.networks.${name}.canConfig) [
      "80-can-port0"
      "80-can-port1"
    ];
in
assert valid pi4Fd;
assert valid pi4Classic;
assert valid pi5;
assert valid pi5Spi;
assert valid pi5SpiOnly;
assert valid pi4Spi;
assert !valid pi5Fd;
assert !valid pi3;
assert pi4Fd.boot.kernelPackages.kernel.pname == "linux";
assert pi5.boot.kernelPackages.kernel.pname == "linux";
assert lib.elem "rp1_pci" pi5.boot.initrd.availableKernelModules;
assert lib.elem "pinctrl-rp1" pi5.boot.initrd.availableKernelModules;
assert lib.elem "pcie-brcmstb" pi5.boot.initrd.availableKernelModules;
assert pi5.hardware.deviceTree.filter == "bcm2712*-rpi-*.dtb";
assert pi5.hardware.raspberry-pi.firmware.uboot.enable;
assert !pi5.boot.loader.generic-extlinux-compatible.useGenerationDeviceTree;
assert pi5.hardware.raspberry-pi.configtxt.settings.pi5.enable_uart == false;
assert
  pi4Fd.hardware.raspberry-pi.configtxt.deviceTreeOverlays.all == [
    {
      vc4-kms-v3d = {
        cma-384 = true;
        noaudio = true;
      };
    }
  ];
assert pi4Classic.hardware.raspberry-pi.configtxt.deviceTreeOverlays.pi4 == mcp2515Overlays;
assert
  lib.filter (
    entry: !(entry ? vc4-kms-v3d)
  ) pi5.hardware.raspberry-pi.configtxt.deviceTreeOverlays.pi5 == mcp2515Overlays;
assert lib.elem { vc4-kms-v3d = { }; } pi5.hardware.raspberry-pi.configtxt.deviceTreeOverlays.pi5;
assert lib.all (can: can.BitRate == "500K" && can.FDMode == false && can.RestartSec == "100ms") (
  canPorts pi4Fd
);
assert lib.all (can: can.BitRate == "500K" && can.FDMode == false && can.RestartSec == "100ms") (
  canPorts pi4Classic
);
assert lib.all (can: can.BitRate == "250K" && can.FDMode == false && can.RestartSec == "0") (
  canPorts pi5
);
assert lib.hasInfix ''KERNELS=="spi0.1", NAME="can-port1"'' pi5.services.udev.extraRules;
assert pi5Spi.hardware.raspberry-pi.configtxt.settings.pi5.dtparam == [ "spi=on" ];
assert pi5SpiOnly.hardware.raspberry-pi.configtxt.settings.pi5.dtparam == [ "spi=on" ];
assert pi5SpiOnly.hardware.deviceTree.overlays == [ ];
assert pi4Spi.hardware.raspberry-pi."4".apply-overlays-dtmerge.enable;
assert (builtins.head pi4Spi.hardware.deviceTree.overlays).name == "spi";
pkgs.runCommand "raspberry-pi-configuration-check" { } ''
  kernelConfig=${pi5.boot.kernelPackages.kernel.configfile}
  for feature in MISC_RP1 PINCTRL_RP1 MACB SPI_DW_MMIO CAN_MCP251X; do
    grep -E "^CONFIG_$feature=(y|m)$" "$kernelConfig"
  done
  firmware=${pkgs.raspberrypifw}/share/raspberrypi/boot
  test -f "$firmware/bcm2712-rpi-5-b.dtb"
  test -f "$firmware/overlays/mcp2515-can0.dtbo"
  test -f "$firmware/overlays/mcp2515-can1.dtbo"
  test -f "$firmware/overlays/vc4-kms-v3d.dtbo"
  cp ${pi5.hardware.raspberry-pi.configtxt.file} config.txt
  grep -Fx '[pi5]' config.txt
  grep -Fx 'enable_uart=0' config.txt
  grep -Fx 'dtparam=spi=on' config.txt
  grep -Fx 'dtoverlay=mcp2515-can0' config.txt
  grep -Fx 'dtoverlay=mcp2515-can1' config.txt
  grep -Fx 'dtparam=oscillator=16000000' config.txt
  grep -Fx 'dtparam=interrupt=23' config.txt
  grep -Fx 'dtparam=interrupt=25' config.txt
  if grep -Eq 'cma-384|noaudio' config.txt; then
    echo "Pi 4 display workarounds leaked into Pi 5 config.txt" >&2
    exit 1
  fi
  mkdir -p "$out"
  cp config.txt "$out/"
''
