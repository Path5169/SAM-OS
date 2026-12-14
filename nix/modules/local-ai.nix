{ config, pkgs, ... }:

{
  # Local-first AI inference service (llama.cpp server, replaceable, zero cloud dependency)
  # Runs as an unprivileged user-level or isolated service with strict memory limits.
  systemd.slices.user-ai = {
    description = "SAM OS Local AI Inference Slice";
    sliceConfig = {
      MemoryHigh = "12G";
      OOMScoreAdjust = 300;
    };
  };

  environment.systemPackages = with pkgs; [
    llama-cpp
  ];
}
