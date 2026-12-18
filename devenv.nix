{ pkgs, lib, ... }:
let
  gui = with pkgs; [ libGL vulkan-loader libxkbcommon wayland xorg.libX11 xorg.libXcursor xorg.libXi xorg.libXrandr ];
in
{
  languages.rust.enable = true;
  packages = [ pkgs.pkg-config pkgs.libnotify pkgs.xdg-utils ] ++ gui;
  env.LD_LIBRARY_PATH = lib.makeLibraryPath gui;
  scripts.gui.exec = "cargo run --release --bin poole-gui";
}
