# hydereport

Report, view and follow issues, discussions and releases across the Hydenix org.
`hr` is the command line tool, `hr-gui` is the native desktop app (Iced, pure Rust).

## Layout
    devenv.nix, devenv.yaml, .envrc   dev shell
    src/
      lib.rs        shared core, used by both binaries
      main.rs       desktop window setup (hr-gui)
      app.rs        App state, messages, update loop, root view
      theme.rs      colors and sizes
      auth.rs       GitHub device-flow login
      backend.rs    GitHub client (issues, discussions, releases)
      config.rs     token and follow/seen state files
      types/        Item, Template (parsing, commands, output insertion)
      system/       shell commands, open URL, notifications
      ui/           reusable pieces: button, card, heading
      views/        sidebar, login, report, list, news
      bin/hr.rs     command line

## Setup
1. Create a GitHub OAuth App and tick **Enable Device Flow**. Only the client ID is needed (no secret).
2. `direnv allow` (or `devenv shell`)
3. `export HYDEREPORT_CLIENT_ID=<client id>` (set it at build time to embed it)
4. `cargo run -- login` (the desktop app can also log in with its own button)

## CLI
    cargo run -- report shell --type bug --cmd "nixos-version"
    cargo run -- list --mine
    cargo run -- follow shell 12
    cargo run -- check --notify

## Desktop app
    gui        # same as: cargo run --release --bin hr-gui

## Hourly notifications (home-manager)
Run `cargo install --path . --bin hr --no-default-features`, then:

    systemd.user.services.hydereport.Service = {
      Type = "oneshot";
      Environment = "PATH=${pkgs.libnotify}/bin";
      ExecStart = "%h/.cargo/bin/hr check --notify";
    };
    systemd.user.timers.hydereport = {
      Timer = { OnCalendar = "hourly"; Persistent = true; };
      Install.WantedBy = [ "timers.target" ];
    };
