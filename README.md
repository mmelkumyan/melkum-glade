
# Tinier Glade

**By Mark Melkumyan & Bryan Chungus**

![x](imgs/title.png)

## What this is

This project is an homage to the game Tiny Glade by Pounce Light. It was written in Rust and Bevy and supports drawing of procedural brick walls and spires.

![x](imgs/glade_hero.gif)

# How to run

**Requirements:** [Rust](https://rustup.rs/) 1.97.1 or newer

```sh
git clone https://github.com/mmelkumyan/tinier-glade
cd tinier-glade
cargo run --release
```

The first build takes a few minutes because Bevy compiles from scratch. Later builds are much faster!

For faster rebuilds while developing, run `cargo run --features dev`.

# Features

## Wall Customization

![x](imgs/walls.png)

Our walls are generated procedurally by instancing cubes along a user drawn spline. You can customize the wall dimensions, brick variation, and more! 

We also provide four wall presets to get you started: castle, wooden, ruins, and tiles.

![x](imgs/gui.png)


## Terrain

The terrain is inspired by topological maps, with lines to indicate elevation, pointy mountain peaks, and winding rivers.

You can cycle through different terrain seeds in the GUI. Find one you like and build your perfect castle!

![x](imgs/terrain.png)

## Future Work

We have many features in mind to make this tool a more complete experience. Here's just a few:
- [ ] Edit existing walls
- [ ] Undo/redo
- [ ] Terrain editing
- [ ] More biomes beyond mountains
