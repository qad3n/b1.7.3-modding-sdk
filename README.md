# b1.7.3-modding-sdk

SDK and build tool for making mods for [b1.7.3-rust-rewrite](https://github.com/qad3n/b1.7.3-rust-rewrite). You don't need the game source to build a mod.

## Quick start

```bash
rustup target add wasm32-unknown-unknown
cargo install --path mod_tool
B173_SDK=/path/to/b1.7.3-modding-sdk/b173_api cargo b173 new mymod
cargo b173 build --path mymod
```

This makes `mymod/target/mymod-0.1.0.bmod`. Drop it in the `mods/` folder of the client and the server.

| Command | What it does |
|---|---|
| `cargo b173 new <id>` | starts a mod |
| `cargo b173 check` | checks `mod.toml` and every data file |
| `cargo b173 build` | makes the `.bmod` |
| `cargo b173 run --client` or `--server` | builds, installs and starts the game |

`run` finds the game on `PATH` or in `B173_BIN_DIR`, and the data folder through `B173_HOME`.

## What a mod looks like

```
mod.toml            id, version, api, side, dependencies
data/<modid>/       content as TOML: blocks, items, recipes, worldgen, tags, states, modify
assets/<modid>/     textures, sounds and lang in the modern resource pack layout
src/lib.rs          code, optional
```

`mod.toml`:

```toml
id = "ruby"
version = "1.2.0"
name = "Ruby"
api = "2.0"
side = "both"       # both, client or server

[depends]
loader = ">=0.1"    # other mods go here or under [optional]
```

A block, in `data/ruby/blocks/`. Blocks and items copy a vanilla template and change what they need:

```toml
template = "minecraft:stone"
hardness = 3.0
texture = "ruby:block/ruby_ore"
name = "Ruby Ore"
tool = { class = "pickaxe", level = 2 }
drops = [{ item = "ruby:ruby", count = [1, 2] }]
```

A change to a block you don't own, in `data/ruby/modify/blocks/`:

```toml
target = "minecraft:bookshelf"
flammability = { encouragement = 30, flammability = 20 }
```

Code runs once at load and registers everything else:

```rust
use b173_api::prelude::*;

#[mod_main]
fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    // blocks, items, events, commands, keybinds, screens
    Ok(())
}
```

Block, item, entity and tile entity logic are trait impls marked `#[block_behavior]`, `#[item_behavior]`, `#[entity_behavior]` or `#[tile_behavior]`.

## Rules that keep mods working together

- Check `ctx.isAuthority()` before you change the world, and check everything a client sends.
- Compare block names, never numeric ids. The loader picks the numbers.
- Change blocks and spawns you don't own with `ctx.blocks().modify(..)` and `modifySpawns(..)` instead of replacing them.
- Store data on things you don't own in your mod's own slot: `entity.setData`, `world.setTileAttachment`, `world.setChunkAttachment`, `setWorldData`, `setStackComponent`.

A mod built for API 2.0 loads on every later 2.x.

## Examples

| Folder | Shows |
|---|---|
| `examples/ruby` | data only: blocks, items, recipes, ore generation |
| `examples/testmod` | every part of the API |
| `examples/energy`, `energy_api`, `machines` | two mods working together through a service |

Their textures are not in the repo. Add PNGs under `examples/<mod>/assets/<mod>/textures/` to see them in game.

## License

MIT or Apache 2.0, at your option. Not affiliated with Mojang or Microsoft.
