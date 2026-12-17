{
  pkgs,
  lib,
  config,
  ...
}:

let
  cfg = config.opendut.raspberry-pi.can.waveshare;
  board = config.opendut.raspberry-pi.board;
  boardFilter = if board == "pi-5" then "pi5" else "pi4";
in
{
  options.opendut.raspberry-pi.can.waveshare = {
    enable = lib.mkEnableOption "Enable the Waveshare CAN hat for the Raspberry Pi";
    model = lib.mkOption {
      type = lib.types.enum [
        "mcp251xfd"
        "mcp2515"
      ];
      default = "mcp251xfd";
      description = ''
        Waveshare 2-CH CAN HAT controller model:
        - `mcp251xfd`: Waveshare 2-CH CAN FD HAT (MCP2518FD, 40 MHz oscillator, SPI0.0 + SPI1.0)
          https://www.waveshare.com/wiki/2-CH_CAN_FD_HAT
        - `mcp2515`: Waveshare 2-CH CAN HAT (MCP2515, 16 MHz oscillator, SPI0.0 + SPI0.1)
          https://www.waveshare.com/wiki/2-CH_CAN_HAT
      '';
    };
    bitrate = lib.mkOption {
      type = lib.types.str;
      default = "500K";
      description = "Classic CAN bitrate for both ports, in systemd-networkd format.";
    };
    restartSec = lib.mkOption {
      type = lib.types.str;
      default = "100ms";
      description = "Bus-off recovery delay for both ports; set to \"0\" to disable automatic restart.";
    };
  };

  config = lib.mkIf cfg.enable {
    assertions = [
      {
        assertion = board != "pi-5" || cfg.model == "mcp2515";
        message = "The Pi 5 Waveshare configuration currently supports only MCP2515; MCP251xfd SPI1 support needs hardware validation.";
      }
    ];
    opendut = {
      can.enable = lib.mkDefault true;
    };

    # Configure overlays via config.txt so the Raspberry Pi firmware applies them
    # https://github.com/NixOS/nixos-hardware/blob/919c16cf46a7acf9b44b2c2444bc39aa094eaa85/raspberry-pi/common/config-txt.nix
    # alongside vc4-kms-v3d before handing the device tree to U-Boot.
    hardware.raspberry-pi.configtxt.settings.${boardFilter}.dtparam = lib.mkIf (board != "pi-5") [
      "spi=on"
    ];
    hardware.raspberry-pi.configtxt.deviceTreeOverlays.${boardFilter} = lib.mkIf (board != "pi-5") (
      if cfg.model == "mcp251xfd" then
        [
          # Equivalent to: dtoverlay=spi1-3cs,cs0_spidev=off
          {
            spi1-3cs = {
              cs0_spidev = false;
            };
          }

          # Equivalent to: dtoverlay=mcp251xfd,spi0-0,oscillator=40000000,interrupt=25
          {
            mcp251xfd = {
              spi0-0 = true;
              oscillator = 40000000;
              interrupt = 25;
            };
          }

          # Equivalent to: dtoverlay=mcp251xfd,spi1-0,oscillator=40000000,interrupt=24
          {
            mcp251xfd = {
              spi1-0 = true;
              oscillator = 40000000;
              interrupt = 24;
            };
          }
        ]
      else if cfg.model == "mcp2515" then
        [
          # Equivalent to: dtoverlay=mcp2515-can0,oscillator=16000000,interrupt=23
          {
            mcp2515-can0 = {
              oscillator = 16000000;
              interrupt = 23;
            };
          }

          # Equivalent to: dtoverlay=mcp2515-can1,oscillator=16000000,interrupt=25
          {
            mcp2515-can1 = {
              oscillator = 16000000;
              interrupt = 25;
            };
          }
        ]
      else
        throw "Unsupported Waveshare CAN HAT model: ${cfg.model}"
    );

    # Enable systemd-networkd to manage network and CAN interfaces
    networking.useNetworkd = true;
    systemd.network.enable = true;

    # Match the SPI device and chip select rather than the probe-order name.
    # Avoid kernel-assigned names like can0, which can race with interface renaming.
    services.udev.extraRules = ''
      ACTION=="add", SUBSYSTEM=="net", ATTR{type}=="280", KERNELS=="spi0.0", NAME="can-port0"
      ACTION=="add", SUBSYSTEM=="net", ATTR{type}=="280", KERNELS=="${
        if cfg.model == "mcp251xfd" then "spi1.0" else "spi0.1"
      }", NAME="can-port1"
      SUBSYSTEM=="spidev", KERNEL=="spidev0.0", GROUP="spi", MODE="0660"
    '';

    # Automatically configure and bring up both ports in Classic CAN 2.0 mode
    systemd.network.networks = {
      "80-can-port0" = {
        matchConfig.Name = "can-port0";
        canConfig = {
          BitRate = cfg.bitrate;
          FDMode = false;
          RestartSec = cfg.restartSec;
        };
        linkConfig.RequiredForOnline = false;
      };

      "80-can-port1" = {
        matchConfig.Name = "can-port1";
        canConfig = {
          BitRate = cfg.bitrate;
          FDMode = false;
          RestartSec = cfg.restartSec;
        };
        linkConfig.RequiredForOnline = false;
      };
    };

    users.groups.spi = { };

    environment.systemPackages = with pkgs; [
      can-utils
    ];
  };
}
