# torus

![torus demo](assets/demo.gif)

ASCII 3D effects that fill empty terminals, tmux panes, and
[muxpad](https://github.com/ohadpr/muxpad) mosaics.

It exists for one reason: idle terminals are boring. Point `torus` at a spare
split and it spins an anti-aliased 3D shape there until you need the pane back.
No config, no daemon, one dependency.

```
torus
```

Press any key to cycle to the next shape. `q`, `Esc`, or `Ctrl-C` quits.

## Install

From source:

```
git clone https://github.com/ohadpr/torus
cd torus
cargo install --path .
```

That drops a `torus` binary on your `PATH` (typically `~/.cargo/bin`).

## Usage

```
torus [--shape NAME] [--fps N]
torus --help
```

| Flag | Description |
| --- | --- |
| `--shape <name>` | Start on a specific shape (otherwise a random one). |
| `--fps <n>` | Target frames per second, `1..=120` (default `15`). |
| `-h`, `--help` | Print help and exit. |

### Shapes

```
torus   cube   filled-cube   sierpinski   icosahedron   mobius   lorenz
```

Examples:

```
torus --shape lorenz       # start on the Lorenz attractor
torus --shape torus --fps 30
```

### Keys

| Key | Action |
| --- | --- |
| any other key | Cycle to the next shape |
| `q` / `Esc` / `Ctrl-C` / `Ctrl-D` | Quit |

## Filling tmux panes

`torus` is happiest as the thing you leave running in a spare split, and it
exits the instant you press a key — so reclaiming the pane is free:

```bash
tmux split-window 'torus'
```

## How it works

The renderer (`src/renderer.rs`) draws into a 2×-supersampled luminance buffer
with a z-buffer, then downsamples each 2×2 block to one character on a
` .,-~:;=!*#$@` ramp. That gives cheap anti-aliasing and depth shading for free.
Each shape just plots lit points; the canvas handles projection and resolution.

## Development

```
cargo build --release   # build
cargo test              # run the test suite
cargo fmt               # format
```

Adding a shape:

1. Create `src/shapes/<name>.rs` implementing the `Shape` trait
   (`fn render(&mut self, canvas: &mut Canvas, t: f32)`).
2. Register the module in `src/shapes/mod.rs`.
3. Add its name to `SHAPE_NAMES` and push it into the `shapes` vector in
   `src/main.rs` — keep those two in the same order.

## License

Dual-licensed under either of

- MIT license ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option.
