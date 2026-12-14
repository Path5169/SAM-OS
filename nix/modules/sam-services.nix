{ config, pkgs, self, ... }:

let
  samCore = self.packages.${pkgs.system}.sam-core;
in
{
  users.groups.sam = {};
  users.users.sam-policy = {
    isSystemUser = true;
    group = "sam";
    description = "SAM OS Policy Engine user";
  };
  users.users.sam-event = {
    isSystemUser = true;
    group = "sam";
    description = "SAM OS Event Bus user";
  };

  systemd.slices.system-sam = {
    description = "SAM OS Control Plane Slice";
    sliceConfig = {
      CPUWeight = 200;
      MemoryLow = "128M";
    };
  };

  systemd.services.sam-eventd = {
    description = "SAM OS Unified Event & Audit Bus";
    wantedBy = [ "multi-user.target" ];
    serviceConfig = {
      ExecStart = "${samCore}/bin/sam-eventd";
      User = "sam-event";
      Group = "sam";
      Slice = "system-sam.slice";
      RuntimeDirectory = "sam";
      StateDirectory = "sam-eventd";
      NoNewPrivileges = true;
      ProtectSystem = "strict";
      ProtectHome = true;
      PrivateTmp = true;
      Restart = "on-failure";
    };
  };

  systemd.services.sam-policyd = {
    description = "SAM OS Capability & Policy Engine";
    wantedBy = [ "multi-user.target" ];
    after = [ "sam-eventd.service" ];
    serviceConfig = {
      ExecStart = "${samCore}/bin/sam-policyd";
      User = "sam-policy";
      Group = "sam";
      Slice = "system-sam.slice";
      RuntimeDirectory = "sam";
      NoNewPrivileges = true;
      ProtectSystem = "strict";
      ProtectHome = true;
      PrivateTmp = true;
      Restart = "on-failure";
    };
  };

  systemd.services.sam-authorityd = {
    description = "SAM OS System Authority Service";
    wantedBy = [ "multi-user.target" ];
    after = [ "sam-policyd.service" "sam-eventd.service" ];
    requires = [ "sam-policyd.service" ];
    serviceConfig = {
      ExecStart = "${samCore}/bin/sam-authorityd";
      Slice = "system-sam.slice";
      RuntimeDirectory = "sam";
      NoNewPrivileges = true;
      ProtectKernelTunables = true;
      ProtectKernelModules = true;
      ProtectControlGroups = false;
      RestrictAddressFamilies = [ "AF_UNIX" "AF_NETLINK" ];
      Restart = "on-failure";
    };
  };

  environment.systemPackages = [ samCore ];
}
