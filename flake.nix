{
  description = "SAM OS - Declarative, Local-First, AI-Native Desktop Operating System";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        config.allowUnfree = true;
      };
    in
    {
      packages.${system} = {
        sam-core = pkgs.rustPlatform.buildRustPackage {
          pname = "sam-core";
          version = "0.1.0";
          src = self;
          cargoLock.lockFile = ./Cargo.lock;
        };
      };

      nixosConfigurations = {
        # Safe QEMU/KVM Virtual Machine target for development and testing
        sam-vm = nixpkgs.lib.nixosSystem {
          inherit system;
          specialArgs = { inherit self; };
          modules = [
            ./nix/configuration.nix
            ./nix/modules/vm-guest.nix
            ./nix/modules/plasma6.nix
            ./nix/modules/sam-services.nix
            ./nix/modules/local-ai.nix
          ];
        };

        # Non-destructive Live USB ISO target for hardware validation
        sam-live-iso = nixpkgs.lib.nixosSystem {
          inherit system;
          specialArgs = { inherit self; };
          modules = [
            "${nixpkgs}/nixos/modules/installer/cd-dvd/installation-cd-graphical-calamares-plasma6.nix"
            ./nix/configuration.nix
            ./nix/hardware/laptop-rtx4050.nix
            ./nix/modules/sam-services.nix
            ./nix/modules/local-ai.nix
          ];
        };

        # Physical laptop target (do not deploy without explicit user authorization)
        sam-laptop = nixpkgs.lib.nixosSystem {
          inherit system;
          specialArgs = { inherit self; };
          modules = [
            ./nix/configuration.nix
            ./nix/hardware/laptop-rtx4050.nix
            ./nix/modules/btrfs-layout.nix
            ./nix/modules/plasma6.nix
            ./nix/modules/sam-services.nix
            ./nix/modules/local-ai.nix
          ];
        };
      };
    };
}
