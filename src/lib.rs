//! What the plugin does, in one sentence.

use phoecord::{Event, Manifest, Outcome, Plugin, host};

/// Lives as long as the plugin is loaded, so its fields keep state between events.
struct MyPlugin {
    seen: u64,
}

#[phoecord::plugin]
impl Plugin for MyPlugin {
    fn new() -> Self {
        MyPlugin { seen: 0 }
    }

    fn manifest(&mut self) -> Manifest {
        // `plugin.toml` wins over this; only the id must be the same.
        phoecord::manifest("my_plugin", "MyPlugin", "Logs the ids of every new message")
    }

    fn on_event(&mut self, event: Event) -> Outcome {
        if let Event::Dispatch(d) = event
            && d.name == "MESSAGE_CREATE"
        {
            // The payload is the whole gateway frame; the message is under `d`.
            let id = |key| d.payload.id_at(&["d", key]).unwrap_or(0);
            self.seen += 1;
            host::log(&format!(
                "message #{}: {} in channel {}",
                self.seen,
                id("id"),
                id("channel_id")
            ));
        }
        Outcome::pass()
    }
}
