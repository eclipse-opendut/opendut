{
  description = "openDuT Nix flake";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    nixos-hardware = {
      url = "github:NixOS/nixos-hardware";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
    crane.url = "github:ipetkov/crane";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { ... }@inputs:
    {
      overlays = import ./.ci/nix/overlays { inherit inputs; };
      nixosModules.opendut = import ./.ci/nix/modules/nixos/opendut;
      nixosModules.opendut-pi-base = import ./.ci/nix/modules/nixos/opendut-pi-base { inherit inputs; };
      nixosConfigurations = import ./.ci/nix/hosts { inherit inputs; };
    }
    // inputs.flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import inputs.nixpkgs {
          inherit system;
          overlays = [ (import inputs.rust-overlay) ];
        };
        craneLib = (inputs.crane.mkLib pkgs).overrideToolchain (
          p: p.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml
        );
      in
      {
        devShells.default = craneLib.devShell {
          packages = with pkgs; [
            bacon
            cargo-deny
            clippy
          ];
        };
        formatter = pkgs.nixfmt-rfc-style;
      }
      //
        inputs.nixpkgs.lib.optionalAttrs
          (builtins.elem system [
            "x86_64-linux"
            "aarch64-linux"
          ])
          {
            packages = import ./.ci/nix/pkgs { inherit pkgs inputs; };
            checks.raspberry-pi = import ./.ci/nix/checks/raspberry-pi.nix { inherit pkgs inputs; };
          }
    );
}
