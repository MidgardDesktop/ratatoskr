# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.0](https://github.com/MidgardDesktop/ratatoskr/compare/v0.3.1...v0.4.0) - 2026-12-29

### Added

- add a settings page for the Midgard settings app ([#44](https://github.com/MidgardDesktop/ratatoskr/pull/44))
- *(history)* keep notification history across restarts ([#23](https://github.com/MidgardDesktop/ratatoskr/pull/23))
- *(history)* limit history to 30 days and 1,000 entries ([#22](https://github.com/MidgardDesktop/ratatoskr/pull/22))
- *(theme)* follow the live Midgard theme and light or dark mode ([#19](https://github.com/MidgardDesktop/ratatoskr/pull/19))

### Changed

- *(config)* [**breaking**] read settings from the shared Midgard config file ([#21](https://github.com/MidgardDesktop/ratatoskr/pull/21))

  settings are no longer read from notifications.toml. To move them,

  1. Find the old file, `$SAOLA_CONFIG_DIR/notifications.toml`, else `$XDG_CONFIG_HOME/saola/notifications.toml`, else `~/.config/saola/notifications.toml`.
  2. Add a `[notifications]` table to `~/.config/midgard/config.toml` and copy your lines under it. The key names are the same, and `[apps]` becomes `[notifications.apps]`.
  3. Delete `notifications.toml`.
  4. If you set `$SAOLA_CONFIG_DIR`, set `$MIDGARD_CONFIG_DIR` in its place. It also moves the theme files.

### Fixed

- *(toast)* keep a popup visible under the pointer ([#65](https://github.com/MidgardDesktop/ratatoskr/pull/65))
- save the notification history before the daemon stops ([#62](https://github.com/MidgardDesktop/ratatoskr/pull/62))
- *(toast)* run the countdown again after a popup changes size ([#59](https://github.com/MidgardDesktop/ratatoskr/pull/59))
- keep the notification count right when several arrive at once ([#58](https://github.com/MidgardDesktop/ratatoskr/pull/58))
- show the newest content when a hidden popup comes back ([#55](https://github.com/MidgardDesktop/ratatoskr/pull/55))
- hide popups on screen when a screen recording starts ([#51](https://github.com/MidgardDesktop/ratatoskr/pull/51))
- keep showing toasts after a screen with the centre is removed ([#49](https://github.com/MidgardDesktop/ratatoskr/pull/49))
- *(centre)* remove the pale line around the panel in Classic ([#47](https://github.com/MidgardDesktop/ratatoskr/pull/47))
- hide toasts while the notification centre is open ([#41](https://github.com/MidgardDesktop/ratatoskr/pull/41))
- *(toast)* keep the life rule inside the card's rounded corners ([#38](https://github.com/MidgardDesktop/ratatoskr/pull/38))
- *(centre)* show a scrollbar only when the entries do not fit ([#36](https://github.com/MidgardDesktop/ratatoskr/pull/36))
- stop keeping cleared notification text in the log and history files ([#35](https://github.com/MidgardDesktop/ratatoskr/pull/35))
- draw the whole shadow around toasts and the notification centre ([#33](https://github.com/MidgardDesktop/ratatoskr/pull/33))

## [0.3.1](https://github.com/JorDunn/ratatoskr/compare/v0.3.0...v0.3.1) - 2026-12-25

### Fixed

- print the version for --version instead of starting the daemon
- *(systemd)* keep retrying when the daemon fails to start

## [0.3.0](https://github.com/JorDunn/ratatoskr/compare/v0.2.0...v0.3.0) - 2026-12-25

### Changed

- [**breaking**] rename the app to ratatoskr, with midgard-notifications as an alias

  the saola-notifications program, package and systemd
  unit are gone. The program is now `ratatoskr`, with
  `midgard-notifications` as an alias, and the unit is
  `midgard-notifications.service`. Before you install, run
  `systemctl --user disable --now saola-notifications.service`. When
  `makepkg -si` asks to remove `saola-notifications`, answer yes; after a
  cargo install, run `cargo uninstall saola-notifications` and delete the
  unit file you copied. Then run `systemctl --user daemon-reload` and
  `systemctl --user enable --now midgard-notifications.service`. Change the
  old name in your niri config, in a `saola-notifications.service.d` folder
  and in `RUST_LOG` filters (`ratatoskr=debug`). `GetServerInformation` now
  answers `Midgard Notifications`, with the vendor `Midgard`. Release tags
  are now `v<version>`.
- *(dbus)* [**breaking**] use the Midgard names on D-Bus

  io.saola.Notifications1 is now
  io.nodetwo.Midgard.Notifications1, at /io/nodetwo/Midgard/Notifications1,
  and captures are read from io.nodetwo.Midgard.Capture1. The old names do
  not work. Install this version together with the saola-panel and
  saola-capture versions that use the new names, and update any script or
  key binding that calls the old name.

## [0.2.0](https://github.com/JorDunn/saola-notifications/compare/saola-notifications-v0.1.1...saola-notifications-v0.2.0) - 2026-09-07

### Added

- move the saola-theme pin to v0.15.0 and close the two follow-up gaps
- move the saola-theme pin to v0.14.0 and remove the nine theme workarounds
- serve live control properties with PropertiesChanged (stage 9)
- bridge saola-capture signals and add auto-DND (stage 8)
- add the notification centre surface (stage 7)
- show action pills and emit ActionInvoked (stage 6)
- boot the layershell daemon and show toast cards (stage 5)
- add the pure notification store and hint parser (stage 4)
- serve the notification and control D-Bus interfaces (stage 3)
- load notifications.toml and reload it on change (stage 2)

### Fixed

- use as_chunks so clippy 1.98 passes in CI
- enable the wgpu and tiny-skia renderers (stage 10)
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
