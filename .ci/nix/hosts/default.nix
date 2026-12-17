{ inputs }:

let
  lib = inputs.nixpkgs.lib;

  mkRaspberryPiHost =
    vars:
    inputs.nixpkgs.lib.nixosSystem {
      specialArgs = {
        inherit inputs vars;
      };
      modules = [
        inputs.self.nixosModules.opendut-pi-base
        ./access.nix
        {
          networking.hostName = vars.hostname;
          system.stateVersion = "26.11";

          opendut = {
            edgar.enable = true;
            raspberry-pi = {
              enable = true;
              board = vars.board;
              can.waveshare = {
                enable = true;
                model = vars.waveshareModel;
                bitrate = vars.canBitrate or "500K";
                restartSec = vars.canRestartSec or "100ms";
              };
            };
          };
        }
      ]
      ++ lib.optional (vars.board == "pi-3") inputs.nixos-hardware.nixosModules.raspberry-pi-3
      ++ lib.optional (vars.board == "pi-4") inputs.nixos-hardware.nixosModules.raspberry-pi-4
      ++ lib.optional (vars.board == "pi-5") inputs.nixos-hardware.nixosModules.raspberry-pi-5;
    };
in
{
  opendut-pi-1 = mkRaspberryPiHost {
    hostname = "opendut-pi-1";
    board = "pi-4";
    waveshareModel = "mcp251xfd";
  };
  opendut-pi-2 = mkRaspberryPiHost {
    hostname = "opendut-pi-2";
    board = "pi-4";
    waveshareModel = "mcp2515";
  };
  opendut-pi-3 = mkRaspberryPiHost {
    hostname = "opendut-pi-3";
    board = "pi-5";
    waveshareModel = "mcp2515";
    canBitrate = "250K";
    canRestartSec = "0";
  };
}
