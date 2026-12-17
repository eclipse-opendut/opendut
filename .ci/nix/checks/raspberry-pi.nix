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
assert pi5.hardware.raspberry-pi.configtxt.deviceTreeOverlays.all == [ ];
assert pi5.hardware.raspberry-pi.configtxt.deviceTreeOverlays.pi5 == [ ];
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
assert pi5SpiOnly.hardware.deviceTree.overlays == [ ];
assert pi4Spi.hardware.raspberry-pi."4".apply-overlays-dtmerge.enable;
assert (builtins.head pi4Spi.hardware.deviceTree.overlays).name == "spi";
pkgs.runCommand "raspberry-pi-configuration-check"
  {
    nativeBuildInputs = [ pkgs.dtc ];
  }
  ''
    kernelConfig=${pi5.boot.kernelPackages.kernel.configfile}
    for feature in MISC_RP1 PINCTRL_RP1 MACB SPI_DW_MMIO CAN_MCP251X; do
      grep -E "^CONFIG_$feature=(y|m)$" "$kernelConfig"
    done
    firmware=${pi5.hardware.raspberry-pi.firmware.package}/share/raspberrypi/boot
    test -f "$firmware/bcm2712-rpi-5-b.dtb"
    test -f "$firmware/overlays/mcp2515-can0.dtbo"
    test -f "$firmware/overlays/mcp2515-can1.dtbo"
    test -f "$firmware/overlays/vc4-kms-v3d.dtbo"
    cp ${pi5.hardware.raspberry-pi.configtxt.file} config.txt
    grep -Fx '[pi5]' config.txt
    grep -Fx 'enable_uart=0' config.txt
    for name in bcm2712-rpi-5-b bcm2712-d-rpi-5-b; do
      dtb="$firmware/$name.dtb"
      test "$(fdtget -t s "$dtb" /__symbols__ clk_rp1_xosc)" != ""
      bus=$(fdtget -t s "$dtb" /__symbols__ pci_ep_bus)
      ethernet=$(fdtget -t s "$dtb" /aliases ethernet0)
      test "$(fdtget -t s "$dtb" "$ethernet" compatible)" = "raspberrypi,rp1-gem"
      test "$(fdtget -t s "$dtb" "$ethernet" status)" = "okay"
      spi=$(fdtget -t s "$dtb" /aliases spi0)
      test "$spi" = "$bus/spi@40050000"
      test "$(fdtget -t s "$dtb" "$spi" compatible)" = "snps,dw-apb-ssi"
      test "$(fdtget -t x "$dtb" "$spi" reg)" = "0 40050000 0 130"
      test "$(fdtget -t u "$dtb" "$spi" interrupts)" = "19 4"
      test "$(fdtget -t u "$dtb" "$spi/can@0" interrupts)" = "23 8"
      test "$(fdtget -t u "$dtb" "$spi/can@1" interrupts)" = "25 8"
      test "$(fdtget -t u "$dtb" /can-oscillator clock-frequency)" = "16000000"
      for port in 0 1; do
        test "$(fdtget -t s "$dtb" "$spi/can@$port" compatible)" = "microchip,mcp2515"
        test "$(fdtget -t u "$dtb" "$spi/can@$port" reg)" = "$port"
        test "$(fdtget -t x "$dtb" "$spi/can@$port" clocks)" = "$(fdtget -t x "$dtb" /can-oscillator phandle)"
        pins=$(fdtget -t s "$dtb" /__symbols__ "can''${port}_irq")
        test "$(fdtget -t x "$dtb" "$spi/can@$port" pinctrl-0)" = "$(fdtget -t x "$dtb" "$pins" phandle)"
        test "$(fdtget -t s "$dtb" "$pins" pins)" = "gpio$((23 + 2 * port))"
      done
      nexus=$(dirname "$bus")
      test "$(fdtget -t x "$dtb" "$spi" interrupt-parent)" = "$(fdtget -t x "$dtb" "$nexus" phandle)"
      gpio=$(fdtget -t s "$dtb" /__symbols__ rp1_gpio)
      test "$(fdtget -t x "$dtb" "$spi/can@0" interrupt-parent)" = "$(fdtget -t x "$dtb" "$gpio" phandle)"
      test "$(fdtget -t x "$dtb" "$spi/can@1" interrupt-parent)" = "$(fdtget -t x "$dtb" "$gpio" phandle)"
      test "$(fdtget -t x "$dtb" "$spi" cs-gpios)" = "$(fdtget -t x "$dtb" "$gpio" phandle) 8 1 $(fdtget -t x "$dtb" "$gpio" phandle) 7 1"
    done
    spiOnly=${pi5SpiOnly.hardware.raspberry-pi.firmware.package}/share/raspberrypi/boot/bcm2712-rpi-5-b.dtb
    spi=$(fdtget -t s "$spiOnly" /aliases spi0)
    test "$(fdtget -t s "$spiOnly" "$spi" status)" = "okay"
    test -z "$(fdtget -l "$spiOnly" "$spi")"
    if grep -Eq 'dtoverlay=(mcp2515|vc4-kms-v3d)' config.txt; then
      echo "Incompatible vendor overlays enabled on the mainline Pi 5 DTB" >&2
      exit 1
    fi
    if grep -Eq 'cma-384|noaudio' config.txt; then
      echo "Pi 4 display workarounds leaked into Pi 5 config.txt" >&2
      exit 1
    fi
    mkdir -p "$out"
    cp config.txt "$out/"
  ''
