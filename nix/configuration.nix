{ config, pkgs, lib, ... }:

{
  nix.settings = {
    experimental-features = [ "nix-command" "flakes" ];
    auto-optimise-store = true;
  };

  boot.loader.systemd-boot.enable = lib.mkDefault true;
  boot.loader.efi.canTouchEfiVariables = lib.mkDefault false; # Safe default for VM/ISO
  boot.kernelPackages = pkgs.linuxPackages_latest;

  networking.hostName = "sam-os";
  networking.networkmanager.enable = true;
  networking.nftables.enable = true;
  networking.firewall = {
    enable = true;
    allowPing = false;
  };

  # Audio & media via PipeWire + WirePlumber
  security.rtkit.enable = true;
  services.pipewire = {
    enable = true;
    alsa.enable = true;
    alsa.support32Bit = true;
    pulse.enable = true;
    wireplumber.enable = true;
  };

  # Desktop portals & accessibility (Plasma 6 automatically configures xdg-desktop-portal-kde)
  xdg.portal.enable = true;
  services.gnome.at-spi2-core.enable = true;

  # Flatpak support for third-party GUI applications
  services.flatpak.enable = true;

  # Compressed zram swap for memory pressure resilience
  zramSwap = {
    enable = true;
    algorithm = "zstd";
    memoryPercent = 50;
  };

  # Core system utilities
  environment.systemPackages = with pkgs; [
    vim
    git
    htop
    btop
    btrfs-progs
    pciutils
    usbutils
    wayland-utils
  ];

  system.stateVersion = "24.11";
}
