# PhoeCord plugin template

A plugin for [PhoeCord](https://github.com/Nanda070/phoecord) in Rust, ready to build. Press **Use this template** above to get your own copy.

You need PhoeCord 1.6.0 or newer and [Rust](https://rustup.rs) 1.88 or newer.

## Make it yours

1. Pick an id, such as `cat_facts`, and put it into `plugin.toml` and into `manifest()` in `src/lib.rs`. It must not be the id of a [built-in plugin](https://phoecord.dev/plugins).
2. Change the name, the description and the author in `plugin.toml`, and the crate's name in `Cargo.toml`.
3. Write the plugin in `src/lib.rs`. In `plugin.toml`, list the [events](https://github.com/Nanda070/phoecord/blob/main/docs/plugins/events.md) it wants to see and the [rights](https://github.com/Nanda070/phoecord/blob/main/docs/plugins/rights.md) it needs.

## Try it

Start Discord with `phoecord launch --transport proxy`, so that PhoeCord notices changes while it runs. Then, in this folder:

```sh
phoecord dev watch .                       # builds and installs after every change
phoecord dev console --plugin my_plugin    # its log lines and events
```

The first time, switch the plugin on in the **Plugins** tab of the PhoeCord window and press Ctrl+R in Discord.

## Give it to others

Raise `version` in `plugin.toml`, commit, and push a tag with the same number:

```sh
git tag v0.1.0
git push origin v0.1.0
```

GitHub builds the plugin and makes a release with `my_plugin.zip`. Anybody can install that with `phoecord install <link to the zip>`. To get into PhoeCord's catalog, commit `Cargo.lock` too and paste the link to your repository into **Add a plugin** in #plugins on [Discord](https://discord.gg/dV3pVd2aDY): the catalog takes your source and builds it itself. More: [Share a plugin](https://phoecord.dev/guides/share-a-plugin).

## More

[All plugin guides](https://github.com/Nanda070/phoecord/blob/main/docs/plugins/README.md) · [TypeScript example](https://github.com/Nanda070/phoecord/tree/main/examples/hello-plugin-ts) · [Discord](https://discord.gg/dV3pVd2aDY)

The template is MIT. Your plugin may have any licence you like: change `LICENSE` and `Cargo.toml`.
