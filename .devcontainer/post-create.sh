#!/usr/bin/env bash
set -euo pipefail

nix profile install nixpkgs#direnv nixpkgs#nix-direnv

mkdir -p "$HOME/.config/direnv"
echo 'source $HOME/.nix-profile/share/nix-direnv/direnvrc' > "$HOME/.config/direnv/direnvrc"
echo 'eval "$(direnv hook bash)"' >> "$HOME/.bashrc"

direnv allow .
# Build the dev shell now so the first terminal opens quickly
direnv exec . true