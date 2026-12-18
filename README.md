# EpiBomberman

A grid-based bomb game written in Rust with macroquad.

## Install

1. Install Rust from <https://rustup.rs>.
2. On Debian or Ubuntu, install the system libraries:

   ```sh
   sudo apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev
   ```

## Build and run

```sh
cargo run
```

## Controls

- Arrow keys: move
- Space: place a bomb

## Check the code

```sh
cargo test
cargo clippy
cargo fmt --check
```

## Why macroquad

The Rust standard library cannot open a window or draw, so a game needs a library.

- **macroquad** provides the window, 2D drawing, keyboard input and the game loop with almost no setup.
- **Bevy** was rejected: its ECS model (entities, components, systems) is a second thing to learn on top of Rust.
