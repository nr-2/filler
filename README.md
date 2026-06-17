# Filler

An AI player for the Filler algorithmic game built in Rust. Two bots compete on a grid called the Anfield, placing randomly generated pieces turn by turn. The player who controls the most territory wins.

## How It Works

Each turn the game engine sends the current board state and a random piece. The AI must place the piece so that **exactly one cell** overlaps with its existing territory, without overlapping the opponent.

### AI Strategy — Voronoi Territory Control

For every valid placement the AI:

1. Finds all legal placements for the current piece
2. Runs multi-source BFS once from its territory
3. Runs multi-source BFS once from the opponent's territory
4. Scores each move using distance, territory, mobility, and pressure
5. Picks the move with the highest score

This is a **Voronoi-based approach** — the AI always moves to maximise the area it can reach before the opponent.

## Project Structure

```
filler/
├── src/
│   ├── main.rs        # Game loop + stdin parsing
│   ├── ai.rs          # Voronoi scoring + move selection
│   ├── board.rs       # Board struct + BFS distances + valid placements
│   ├── parser.rs      # Input parsers (board header, piece header, rows)
│   ├── piece.rs       # Piece struct
│   ├── player.rs      # Player struct (symbols per player number)
│   └── lib.rs         # Public module exports
├── tests/
│   └── filler_tests.rs  # Unit tests
├── docker_image/
│   ├── linux_game_engine
│   ├── linux_robots/
│   └── maps/
├── Cargo.toml
└── Dockerfile
```

## Prerequisites

- Rust (stable)
- SDL2 (only needed for the optional visualizer)

```bash
# SDL2 on Ubuntu/Debian
sudo apt-get install libsdl2-dev
```

## Build

**Standard build (for Docker):**
```bash
cargo build --release --target x86_64-unknown-linux-musl
```

**Local build with visualizer:**
```bash
cargo build --release --features visualizer
```

The normal audit/game-engine commands do not need the visualizer feature. Use it only when you want to open the SDL window locally.

Example visualizer run:
```bash
cargo build --release --features visualizer
cd docker_image
./game_engine -q -f maps/map02 -p1 robots/bender -p2 ../target/release/filler
```

## Run

Go into the `docker_image` folder and run the game engine:

```bash
cd docker_image
## Audit / Quick Validation (commands only)

> Run inside the container at `/filler`.

```bash
# 0) Basic run
./game_engine -f maps/map01 -p1 robots/bender -p2 robots/terminator


# map00 vs wall_e (p1 = student bot)
./game_engine -f maps/map00 -p1 ../target/release/filler -p2 robots/wall_e

# map00 vs wall_e (p2 = student bot)
./game_engine -f maps/map00 -p1 robots/wall_e -p2 ../target/release/filler

# map01 vs h2_d2 (p1 = student bot)
./game_engine -f maps/map01 -p1 ../target/release/filler -p2 robots/h2_d2

# map01 vs h2_d2 (p2 = student bot)
./game_engine -f maps/map01 -p1 robots/h2_d2 -p2 ../target/release/filler

# map02 vs bender (p1 = student bot)
./game_engine -f maps/map02 -p1 ../target/release/filler -p2 robots/bender

# map02 vs bender (p2 = student bot)
./game_engine -q -f maps/map02 -p1 robots/bender -p2 ../target/release/filler

./game_engine -f maps/map02 -p1 robots/bender -p2 ../target/release/filler

# 2) Bonus: try any extra map you choose vs terminator
./game_engine -f maps/map01 -p1 ../target/release/filler  -p2 robots/terminator
```

## Docker


```bash
cd docker_image
docker build -t filler .
docker run -v "$(pwd)/solution":/filler/solution -it filler
```

Inside the container:
```bash
./game_engine -f maps/map01 -p1 solution/filler -p2 robots/terminator
```

## Tests

```bash
cargo test
```

Covers:
- Input parsing (board header, piece header, board rows, player number)
- Valid placement logic (exactly 1 overlap, 0 opponent overlap)
- Boundary conditions (piece never exceeds board edges)
- Output format (`X Y\n`)

## Game Engine Flags

| Flag | Description |
|---|---|
| `-f` | Map file path |
| `-p1` | Player 1 binary |
| `-p2` | Player 2 binary |
| `-q` | Quiet mode |
| `-s` | Random seed |
| `-t` | Timeout in seconds (default 10) |
| `-r` | Throttle refresh rate |

## Player Symbols

| Player | Territory | Last placed |
|---|---|---|
| Player 1 | `@` | `a` |
| Player 2 | `$` | `s` |
```





 ./linux_game_engine -f maps/map01 -p1 linux_robots/bender -p2 linux_robots/bender



  ./linux_gam./linux_game_enginep01 maps/map01get/r../target/release/fillerrobotlinux_robots/wall_e
