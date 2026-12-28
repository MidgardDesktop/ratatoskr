//! Notices that a screen was removed.
//!
//! # Why the daemon watches screens itself (teaching note)
//!
//! A compositor closes a layer surface when its screen goes away. The
//! program hears of most closed surfaces as `window::Event::Closed`, but not
//! of these: when a `wl_output` is removed, `layershellev` 0.19.1 takes the
//! surfaces on it out of its list first (`output_destroyed`) and reports them
//! closed afterwards, and `iced_layershell` then finds no surface for the id
//! and sends nothing. Nothing else in `iced` says that a screen left.
//!
//! So a second, very small Wayland connection listens to the registry. It
//! binds nothing and only reports that *a* screen was removed: it cannot
//! say which surfaces were on it, because `iced_layershell` does not tell.

use std::collections::HashSet;

use futures::Stream;
use futures::channel::mpsc::{self, UnboundedSender};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_output::WlOutput, wl_registry};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};

/// The registry names of the screens that are there now. A removal names
/// only a number, so this is how it is known to be a screen.
#[derive(Debug, Default)]
struct Screens(HashSet<u32>);

impl Screens {
    fn added(&mut self, name: u32, interface: &str) {
        if interface == WlOutput::interface().name {
            self.0.insert(name);
        }
    }

    /// Whether the removed global was a screen.
    fn removed(&mut self, name: u32) -> bool {
        self.0.remove(&name)
    }
}

struct Watcher {
    screens: Screens,
    removals: UnboundedSender<()>,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Watcher {
    fn event(
        watcher: &mut Self,
        _: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_registry::Event::Global {
                name, interface, ..
            } => watcher.screens.added(name, &interface),
            wl_registry::Event::GlobalRemove { name } if watcher.screens.removed(name) => {
                // Fails only when nothing listens any more.
                let _ = watcher.removals.unbounded_send(());
            }
            _ => {}
        }
    }
}

/// Listens until the compositor or the listener goes away.
fn watch(removals: UnboundedSender<()>) -> Result<(), Box<dyn std::error::Error>> {
    let connection = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<Watcher>(&connection)?;
    let mut watcher = Watcher {
        screens: Screens::default(),
        removals,
    };
    // The screens already there are in the list, not in events.
    globals.contents().with_list(|list| {
        for global in list {
            watcher.screens.added(global.name, &global.interface);
        }
    });
    while !watcher.removals.is_closed() {
        queue.blocking_dispatch(&mut watcher)?;
    }
    Ok(())
}

/// One item for each screen that is removed.
///
/// It reads on a thread of its own, with no runtime, that sleeps until the
/// compositor says something.
pub fn removals() -> impl Stream<Item = ()> {
    let (sender, receiver) = mpsc::unbounded();
    let spawned = std::thread::Builder::new()
        .name("outputs".to_string())
        .spawn(move || {
            if let Err(error) = watch(sender) {
                tracing::warn!(
                    %error,
                    "ratatoskr: cannot watch for removed screens — a notification surface on an \
                     unplugged screen may not come back"
                );
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "ratatoskr: cannot start the screen watcher");
    }
    receiver
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_a_screen_is_reported_once() {
        let mut screens = Screens::default();
        screens.added(3, "wl_output");

        assert!(screens.removed(3));
        assert!(!screens.removed(3));
    }

    #[test]
    fn removing_anything_else_is_not() {
        let mut screens = Screens::default();
        screens.added(3, "wl_seat");

        assert!(!screens.removed(3));
        assert!(!screens.removed(4));
    }
}
