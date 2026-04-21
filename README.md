# cosmic-applet-voxtype

COSMIC desktop panel applet for Pop!_OS that shows the status of the Voxtype push-to-talk daemon.

## Features

- Microphone icon in panel (`audio-input-microphone-symbolic`)
- Grey when idle and red while recording
- Left-click runs `voxtype record toggle`
- Polling every 500ms:
  - `systemctl --user is-active voxtype`
  - `journalctl --user -u voxtype -n 5 --no-pager`
- Popup on click with:
  - Current status (`Idle` or `Recording`)
  - `Toggle` button (`voxtype record toggle`)
  - `Stop` button (`voxtype record cancel`)

## App ID

`dev.voxtype.CosmicAppletVoxtype`

## Build

```bash
make build
```

or:

```bash
cargo build
```

## Install

```bash
sudo make install
```

This installs:

- Binary: `/usr/bin/cosmic-applet-voxtype`
- Desktop entry: `/usr/share/applications/dev.voxtype.CosmicAppletVoxtype.desktop`

## Uninstall

```bash
sudo make uninstall
```
