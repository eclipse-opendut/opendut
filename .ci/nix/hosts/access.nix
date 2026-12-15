{
  users = {
    mutableUsers = false;
    users =
      let
        sshAuthorizedKeys = [
          "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAACAQDAcXPmWMVEyT568uv/DlOrF61OGra2ZT1Xf8ZGlPY0wsUsMuF0HyrZPVOaVOoWldlqneA36ljP7gcZwFEMWRa0tRDPC9AYr7IGY3bIW8mde3/YsY2xGTr5g2XPwnjM8GUiuSuQWfMiLLM8vuZ61LnwV/2/OJyYTY34DiGRAYcqf+/WAXowZ5mo750NmAD+h8/vW+6O4X4H9WV8bzPAddhdTmHN8MCczfIV1sxoSj2xKXkQ94PN5/1PstU6Y/ZOLvSIoaW2p51X8GPDbJ43MTfW6eGhYuFqD/TWXseZUzDiDyfds7Bf7Tsy55Wlxd6chtLQhif1QwQww4e7A3DeTRZwIjQEnlaLso8jzlDYTS4RQgMRDJs+awBrvrCc6pMII4apmbWJW2BTgjofS0IH2jV13EOgYRsmyoOOc9RCq5xtciqBehn60a3mOQh4T75UFW6IHVZhOCtyjEeEQNjhe/zEgp//TwbonKrrifTyigdTxp4TKbjC+iy+fNrIwTB/Nl8yMgQYO5+FJGESWSyBvFNMXBj8sOnXLBdP4MgQ59FRr4dYJoPfb41+4rdEJb2pDjO97oleKkZ9c6u/VNLyK3BriNrkV3y2vXuB2ugP7H/aBe4SgAmN75vXQb+zzvAK42dj9ZaXF7JtCje+D2kZ3FYAa9ywrPL5oXsOLCIwH4lYYQ== reimarstier"
          "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIAkJANvlpdyVivRCYMcX1RfE6DUi8WNB6OTZdVuDNuod"
          "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQCeW69V+WWaNNqI7h9J+gRPzonxEW+WBO4mPS2IPVr95WXIG6+PhIv+RaLHJl1rafEd5X2h6uvPfBFBKEr2XFI6DbrMj63gCk1KNF5KwTCfaZfBaADn0YWwZXyEsHecJ5S2zwgZH2I4ScbAvK9v/5Nxv7aZbBpmHdDSpncNy+SpHFgyHMftxZAKGS2lDLKtNhe/sqncidC9gDAfni3MfX8yaldrEUdTNRgMAAoL6nMB4kvLeuQf+WKZ4IpWi2Zivk3cOcc4pO/MG1Y5EdpIxPpqEnk/iK9kAYcaL8GNNFDKwu/Tpqx9UbYzCbLzozG10iHypINrN6m6OXbgwQushdZR FMAERKL frank.maerkle@mercedes-benz.com"
        ];
      in
      {
        nixos = {
          uid = 1000;
          isNormalUser = true;
          extraGroups = [ "wheel" ];
          home = "/home/nixos";
          openssh.authorizedKeys.keys = sshAuthorizedKeys;
        };
        root = {
          openssh.authorizedKeys.keys = sshAuthorizedKeys;
        };
      };
  };
}
