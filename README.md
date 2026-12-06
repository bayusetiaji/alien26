# ALIEN 26

A small, self-contained tribute to *Space Invaders*, written in Rust with
[macroquad](https://macroquad.rs/).

Everything is drawn with primitive shapes and procedurally generated sound
effects — there are no asset files to manage.

See [GDD.md](GDD.md) for the full game design document (in Indonesian).

## Run

```sh
cargo run --release
```

`cargo run` (debug) also works; the dev profile is set up to keep the game
smooth while remaining debuggable.

## Controls

| Key | Action |
| --- | --- |
| `A` / `D` or `←` / `→` | Move |
| `Space` | Fire |
| `P` / `Esc` | Pause / resume |
| `M` | Mute / unmute |
| `Enter` | Start / restart |

## What is in the game

- 5 × 11 invader formation that marches, speeds up as it thins out, and
  descends one row at a time
- Three invader types with two animation frames and classic point values
  (30 / 20 / 10)
- Destructible shields that are carved away by both player shots and
  falling bombs
- A bonus mystery UFO that crosses the top of the screen
- Enemy bombs with several difficulty settings per wave
- Extra ship every 4,000 points
- Persistent high score (`alien26.highscore`)
- Screen shake-free retro presentation: pixel sprites, starfield, scanlines,
  particle explosions and floating score popups
- Procedurally synthesised 8-bit style sound effects, including the classic
  four-note marching loop

## Code layout

| File | Purpose |
| --- | --- |
| `src/main.rs` | Window setup and the main loop |
| `src/game.rs` | Game state, simulation, collisions and rendering |
| `src/sprites.rs` | ASCII pixel-art sprites and the sprite renderer |
| `src/audio.rs` | In-memory WAV synthesis and sound playback |
| `src/rng.rs` | Tiny xorshift RNG used for game randomness |

Gameplay tuning (movement speed, fire rate, march tempo, bomb pressure,
UFO timing and score rewards) lives in the constants near the top of
`src/game.rs`.
