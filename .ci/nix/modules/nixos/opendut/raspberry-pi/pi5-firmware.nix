{
  pkgs,
  kernel,
  firmware,
  spiEnabled,
  canEnabled,
}:

let
  overlay = pkgs.writeText "opendut-pi5-spi.dts" ''
    /dts-v1/;
    /plugin/;

    / {
      fragment@0 {
        target-path = "/axi/pcie@1000120000/rp1_nexus";
        rp1_interrupts: __overlay__ {
          interrupt-controller;
          #interrupt-cells = <2>;
        };
      };
      fragment@1 {
        target = <&rp1_gpio>;
        __overlay__ {
          spi0_pins: spi0-state {
            function = "spi0";
            pins = "gpio9", "gpio10", "gpio11";
            bias-disable;
          };
          spi0_cs: spi0-cs-state {
            function = "gpio";
            pins = "gpio7", "gpio8";
            bias-pull-up;
          };
          ${pkgs.lib.optionalString canEnabled ''
            can0_irq: can0-irq-state {
              function = "gpio";
              pins = "gpio23";
              input-enable;
              bias-pull-up;
            };
            can1_irq: can1-irq-state {
              function = "gpio";
              pins = "gpio25";
              input-enable;
              bias-pull-up;
            };
          ''}
        };
      };
      fragment@2 {
        target = <&pci_ep_bus>;
        __overlay__ {
          #address-cells = <2>;
          #size-cells = <2>;
          spi0: spi@40050000 {
            compatible = "snps,dw-apb-ssi";
            reg = <0 0x40050000 0 0x130>;
            interrupt-parent = <&rp1_interrupts>;
            interrupts = <19 4>;
            clocks = <&rp1_clocks 12>;
            clock-names = "ssi_clk";
            #address-cells = <1>;
            #size-cells = <0>;
            num-cs = <2>;
            cs-gpios = <&rp1_gpio 8 1>, <&rp1_gpio 7 1>;
            pinctrl-names = "default";
            pinctrl-0 = <&spi0_pins &spi0_cs>;
            status = "okay";
            ${pkgs.lib.optionalString canEnabled ''
              can0: can@0 {
                compatible = "microchip,mcp2515";
                reg = <0>;
                spi-max-frequency = <10000000>;
                interrupt-parent = <&rp1_gpio>;
                interrupts = <23 8>;
                clocks = <&can_osc>;
                pinctrl-names = "default";
                pinctrl-0 = <&can0_irq>;
              };
              can1: can@1 {
                compatible = "microchip,mcp2515";
                reg = <1>;
                spi-max-frequency = <10000000>;
                interrupt-parent = <&rp1_gpio>;
                interrupts = <25 8>;
                clocks = <&can_osc>;
                pinctrl-names = "default";
                pinctrl-0 = <&can1_irq>;
              };
            ''}
          };
        };
      };
      ${pkgs.lib.optionalString canEnabled ''
        fragment@4 {
          target-path = "/";
          __overlay__ {
            can_osc: can-oscillator {
              compatible = "fixed-clock";
              #clock-cells = <0>;
              clock-frequency = <16000000>;
            };
          };
        };
      ''}
    };
  '';
in
pkgs.runCommand "raspberrypi-firmware-mainline-${kernel.version}"
  {
    nativeBuildInputs = [ pkgs.buildPackages.dtc ];
  }
  ''
    mkdir -p "$out/share/raspberrypi"
    cp -rs ${firmware}/share/raspberrypi/boot "$out/share/raspberrypi/"
    boot="$out/share/raspberrypi/boot"
    chmod u+w "$boot"
    ${pkgs.lib.optionalString spiEnabled ''
      dtc -@ -I dts -O dtb -o spi.dtbo ${overlay}
    ''}
    for name in bcm2712-rpi-5-b bcm2712-d-rpi-5-b; do
      source=${kernel}/dtbs/broadcom/$name.dtb
      test -f "$source"
      # Reject the runtime-RP1-overlay variant: SPI needs the populated RP1 bus.
      test "$(fdtget -t s "$source" /__symbols__ clk_rp1_xosc)" != ""
      test "$(fdtget -t s "$source" /__symbols__ pci_ep_bus)" != ""
      rm -f "$boot/$name.dtb"
      ${
        if spiEnabled then
          ''
            fdtoverlay -i "$source" -o "$boot/$name.dtb" spi.dtbo
            fdtput -t s "$boot/$name.dtb" /aliases spi0 \
              "$(fdtget -t s "$boot/$name.dtb" /__symbols__ spi0)"
          ''
        else
          ''
            cp "$source" "$boot/$name.dtb"
          ''
      }
    done
  ''
