# Noughts and Pawns
**Noughts&Pawns** is a two-player  strategy game that mixes chess and noughts and crosses (tic-tac-toe). Instead of placing Os and Xs (noughts and crosses), players place and move chess pieces (pawn, rook, bishop, knight) with the goal of creating four pieces in a row, a column or a diagonal of the 4x4 board.

It is inspired by the 1995 board game *Tic Tac Chec* and has its own rule set. 
I built it to practice [Rust](https://rust-lang.org/) and [Bevy](https://bevy.org/) by making a complete game: game logic, UI, multi-resolution assets and desktop/web builds.

**Play it in the browser:** [itch.io page](https://sdrucito.itch.io/noughts-and-pawns)

## Status

- Playable now: local two-player game, optional per-move timer, pause menu, rules screen, window and resolution options (desktop), touch input in the web build.
- In development: AI opponent with three difficulty levels, draw rule, puzzle scenarios and rule variants.

## How to play
The White player starts first. On your turn, you either **place** a piece from your reserve on any empty square or **move** one of your pieces already on the board.
Each piece moves and captures like in chess: 
- Pawn: moves forward by one square, captures diagonally. When it reaches the edge of the board, its movement direction is reversed;
- Rook: moves in straight lines;
- Bishop: moves diagonally;
- Knight: L-shaped moves (and can jump over other pieces).

A captured piece returns to its owner's reserve and can be placed again.
To win, a player must **line up all 4 of your pieces** in a row, column or diagonal.

## Run it
You need a recent stable [Rust toolchain](https://rustup.rs/). On Linux you also need Bevy's system libraries: see the [Bevy setup guide](https://bevy.org/learn/quick-start/getting-started/setup/).

```bash
cd ./noughts-and-pawns
cargo run --bin noughts-and-pawns-bevy_app
```
 
Add `--release` for better performance.

## Project structure

- `game_core`: game logic (rules, move generation, win detection), independent of Bevy.
- `bevy_app`: the Bevy front end (rendering, input, UI).
- `cli_app`: a text-mode front end used to test the core (no longer maintained).
- `tools/asset_gen`: tools outside game.

## Credits

See [CREDITS.md](CREDITS.md).

## License

The source code is licensed under the PolyForm Strict License 1.0.0
(see LICENSE.md): noncommercial use only; no distribution, no changes
or derivative works.
Text and data mining and AI training are expressly reserved
(Art. 4(3), Directive (EU) 2019/790).
Third-party material keeps its own license: piece art by Joszs
(CC BY 4.0), Bevy (MIT/Apache-2.0), Fredoka (OFL). See CREDITS.md.
