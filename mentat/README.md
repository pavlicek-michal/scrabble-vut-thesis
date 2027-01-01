# Mentat, the engine of Slovosled

Finds and judges moves in Czech Scrabble. A library without dependencies, used by the server in
`../backend`. Created as a part of the bachelor's thesis of Michal Pavlíček at VUT Brno, 2025, and
rewritten afterwards.

```rust
let engine = Engine::load(Path::new("dictionary.txt"))?;
let found = engine.find(&position, Strategy::Deep, effort, None); // the best first
```

## How it chooses a move

| `Strategy` | Used by          | Value of a move                                                  |
| ---------- | ---------------- | ---------------------------------------------------------------- |
| `Casual`   | easiest opponent | near a small number of points, at most four letters, no jokers   |
| `Amateur`  | easy opponent    | near a middling number of points, at most five letters, no jokers |
| `Greedy`   | medium opponent  | points                                                           |
| `Static`   | hard, analysis   | points and what the letters that stay on the rack are worth      |
| `Deep`     | hardest, checks  | simulations; with an empty bag a search till the end of the game |

- **Exchanges** are compared with words in all strategies but the first three.
- **Letters that stay** (`leaves.rs`): every letter and every pair has a weight, separately for one
  to six letters. The `train` program learns them by least squares from games of the engine against
  itself: how much more than usual the next move brings with these letters.
- **Simulations** (`simulate.rs`): the best 24 words and 4 exchanges are tried with random racks of
  the opponent and orders of the bag. The opponent answers, the player moves again, and what stays on
  both racks is counted. All candidates get the same luck and those that are clearly worse are left
  out early. With at most a few letters in the bag the games are played to the end.
- **The chance to win** (`outlook.rs`) comes from the lead and the number of unseen letters, learnt
  from the same games.
- **The end of the game** (`endgame.rs`): the opponent's letters are known. Alpha-beta search with
  iterative deepening and a table of positions shared by all threads. Lists of words are reused, only
  lines that changed are generated again. When the time runs out (full racks with a joker), the
  result is marked as `Search` instead of `Exact`.

## Other files

- `lexicon.rs`: the dictionary as a minimal GADDAG in one array of numbers
- `moves.rs`: generates all moves without copying anything, points are counted on the way
- `board.rs`, `rack.rs`, `letters.rs`: letters are numbers, sets of letters are bits
- `state.rs`: a game with all letters known, for simulations
- `engine.rs`: the interface for the server
- `data/`: what `train` learnt
- `rack_leaves.txt`, `recorded_games/`: data of the original engine, used only in the thesis

## Programs

```bash
# learns the data again, after a change of the dictionary (about 6 minutes)
cargo run --release -p mentat --bin train -- dictionary/combined.dic mentat/data
# a match of two strategies; every deal is played twice with swapped sides
cargo run --release -p mentat --bin duel -- dictionary/combined.dic static greedy 1000
```

## Measurements

On an Apple laptop with 10 cores and the dictionary of the thesis, which has 930 thousand words. The
original engine is the one from the thesis.

|                         | original | now     |
| ----------------------- | -------- | ------- |
| memory of the server    | 7,631 MB | 75 MB   |
| a `Static` move         | 14 ms    | 0.35 ms |
| the longest `Deep` move | minutes  | 5 s     |

| Match                                  | Games  | Won          | Average points |
| -------------------------------------- | ------ | ------------ | -------------- |
| `Static` against `Greedy`              | 20,000 | 66.1 % ± 0.7 | 354 : 326      |
| `Static` against the original `Static` | 1,000  | 64.0 % ± 3.0 | 359 : 331      |
| `Deep` (200 tries) against `Static`    | 160    | 63.1 % ± 7.5 | 370 : 344      |

With the present dictionary of two million words a `Static` move takes 0.46 ms, and `Static` won
67.7 % ± 0.6 of 20,000 games against `Greedy`, with 385 : 351 points on average. Learning again was
worth it: with what it had learnt from the old dictionary it won 66.0 % ± 0.7.

In 60 ends of games where the bag had just run out, the search gained 5.6 points on average against
playing on with `Static`. In a second it solved 35 of them exactly.

The hard level of the app (`Deep`, up to 5 seconds a move) against `Greedy` won 255 of 300 games
(85 %), lost 41 and drew 4, with 382 : 310 points on average. This was measured just before the
comparison of words in `simulate.rs` was made fairer.

### Tried without success

Each change played against the normal `Deep`, both with 100 tries. None of them is in the code.

| Change                                               | Games | Won          |
| ---------------------------------------------------- | ----- | ------------ |
| choosing the highest chance to win instead of points | 3,000 | 50.1 % ± 1.8 |
| guessing the opponent's letters from their last move | 1,000 | 47.0 % ± 3.1 |
| four turns ahead                                     | 800   | 46.2 % ± 3.5 |
| playing till the end from 20 unseen letters          | 800   | 47.6 % ± 3.5 |
