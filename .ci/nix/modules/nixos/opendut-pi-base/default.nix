{ inputs }:
{ lib, pkgs, ... }:
{
  imports = [
    ./hardware-configuration.nix
    ../opendut
  ];

  nixpkgs.overlays = [ inputs.self.overlays.opendut ];

  nix = {
    package = lib.mkDefault pkgs.nixVersions.latest;
    channel.enable = lib.mkDefault false;
    settings = {
      warn-dirty = lib.mkDefault false;
      experimental-features = [
        "flakes"
        "nix-command"
      ];
    };
    registry.nixpkgs.flake = lib.mkDefault inputs.nixpkgs;
    optimise.automatic = lib.mkDefault true;
    gc = {
      automatic = lib.mkDefault true;
      dates = lib.mkDefault "daily";
      options = lib.mkDefault "--delete-older-than 30d";
    };
  };

  networking = {
    firewall.enable = lib.mkDefault true;
    useDHCP = lib.mkDefault true;
  };

  services.openssh.enable = lib.mkDefault true;
  time.timeZone = lib.mkDefault "Europe/Berlin";
  console.keyMap = lib.mkDefault "de";

  environment.systemPackages = with pkgs; [
    ghostty.terminfo
    helix
    tmux
    zellij
    curl
    dnsutils
    fastfetch
    file
    gitMinimal
    jq
    ripgrep
    usbutils
    wget
    yq-go
  ];
}
