# Poole

Report, view and follow issues, discussions and releases across GitHub organisations.
`poole` is the command line tool, `poole-gui` is the native desktop app (Iced, pure Rust).

## Profiles
A profile is a slug, an organisation and the OAuth app (client ID) used to sign in. Each has its own token.

- **Built in:** `presets.json` entries with `"builtin": true` are always available.
- **Market:** the other entries of `presets.json`. Install one with your own client ID and pick your own slug.
- **Custom:** add any organisation by hand.

Edit `presets.json` to change the built-in profiles and the market. `POOLE_CLIENT_ID` (runtime or build time) fills the client ID of built-in profiles that leave it empty.

    poole profile market
    poole profile add my-nixos --from nixos --client-id <id>
    poole profile add other --org SomeOrg --client-id <id>
    poole profile list
    poole profile use my-nixos
    poole login -p my-nixos

## Setup
1. Create a GitHub OAuth App and tick **Enable Device Flow**. Only the client ID is needed (no secret).
2. `direnv allow` (or `devenv shell`)
3. `poole profile add <slug> --org <org> --client-id <id>`, then `poole login`

## CLI
    poole report shell --type bug --cmd "nixos-version"
    poole -p my-nixos list --mine
    poole follow shell 12
    poole check --notify --all

## Desktop app
    gui        # same as: cargo run --release --bin poole-gui

The sidebar switches profiles, and the Profiles tab has the market and the form.

## Layout
    src/
      lib.rs        shared core, used by both binaries
      main.rs       desktop window setup (poole-gui)
      app.rs        App state, messages, update loop, root view
      theme.rs      colors and sizes
      auth.rs       GitHub device-flow login
      backend.rs    GitHub client for one profile
      config.rs     profiles, tokens and state files
      types/        Item, Profile, Template
      system/       shell commands, open URL, notifications
      ui/           reusable pieces: button, card, heading
      views/        sidebar, login, profiles, report, list, news
      bin/hr.rs     command line (binary `poole`)

## Hourly notifications (home-manager)
Run `cargo install --path . --bin poole --no-default-features`, then:

    systemd.user.services.poole.Service = {
      Type = "oneshot";
      Environment = "PATH=${pkgs.libnotify}/bin";
      ExecStart = "%h/.cargo/bin/poole check --notify --all";
    };
    systemd.user.timers.poole = {
      Timer = { OnCalendar = "hourly"; Persistent = true; };
      Install.WantedBy = [ "timers.target" ];
    };
