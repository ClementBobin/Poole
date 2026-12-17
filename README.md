# Poole

Report, view and follow issues, discussions and releases across a GitHub organisation.

Poole is built in two independent parts:

1. **The app** (`poole`, `poole-gui`): generic, contains no client ID and no organisation. Built and released automatically.
2. **The config** (`config.toml`): the OAuth client ID and the organisation. Defined per machine or per fleet, outside the app, so changing it never needs a rebuild.

## Configuration

Lookup order, first hit wins:

| Setting | Environment | Config file key |
|---|---|---|
| OAuth client ID | `POOLE_CLIENT_ID` or `POOLE_CLIENT_ID_FILE` | `client_id` or `client_id_file` |
| Organisation | `POOLE_ORG` | `org` |

Config files: `$POOLE_CONFIG` if set, otherwise `~/.config/poole/config.toml` then `/etc/poole/config.toml` (user overrides system). Last fallback: values set at build time (`POOLE_CLIENT_ID=... cargo build`). The organisation defaults to `Hydenix`.

```toml
client_id = "Iv1.xxxxxxxxxxxx"      # or: client_id_file = "/run/secrets/poole-client-id"
org = "Hydenix"
```

Create a GitHub OAuth App with **Enable Device Flow** ticked. Only the client ID is needed, there is no client secret.

## Use

    poole login
    poole report shell --type bug --cmd "nixos-version"
    poole list --mine
    poole follow shell 12
    poole check --notify
    poole-gui

## Releases

Commits on `main` follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`...). A bot keeps a "release" pull request up to date; merging it bumps the version, tags it, publishes the GitHub release and attaches Linux `x86_64` and `aarch64` tarballs with checksums. Nothing to run by hand.

## Development

    devenv shell
    export POOLE_CLIENT_ID=<client id>
    cargo run -- login
