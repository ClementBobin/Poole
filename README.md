# hydereport

Report, view and follow issues, discussions and releases across the Hydenix org.

## Setup
1. Create a GitHub OAuth App and tick **Enable Device Flow**. Only the client ID is needed (no secret).
2. `devenv shell`
3. `export HYDEREPORT_CLIENT_ID=<client id>` (set it at build time to embed it)
4. `cargo run -- login`

## Use
    cargo run -- report shell --type bug --cmd "nixos-version"
    cargo run -- list --mine
    cargo run -- follow shell 12
    cargo run -- check --notify
    cargo run --bin hr-gui

## Hourly notifications (home-manager)
Run `cargo install --path .`, then:

    systemd.user.services.hydereport.Service = {
      Type = "oneshot";
      Environment = "PATH=${pkgs.libnotify}/bin";
      ExecStart = "%h/.cargo/bin/hr check --notify";
    };
    systemd.user.timers.hydereport = {
      Timer = { OnCalendar = "hourly"; Persistent = true; };
      Install.WantedBy = [ "timers.target" ];
    };
