{ pkgs, lib, ... }:
let
  gui = with pkgs; [ libGL libxkbcommon wayland xorg.libX11 xorg.libXcursor xorg.libXi xorg.libXrandr ];
in
{
  languages.rust.enable = true;
  packages = [ pkgs.pkg-config pkgs.libnotify ] ++ gui;
  env.LD_LIBRARY_PATH = lib.makeLibraryPath gui;
}
