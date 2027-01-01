# The rules in Lean

A second, independent write-up of part of Carranta's rules, with proofs about
every game it allows, and a check that the real engine plays the same way.

- `Carranta/Rules.lean`: turns, income, sevens and the robber,
  building, bank trades and winning.
- `Carranta/Proofs.lean`: what is proved. The statements are at the end.
- `Check.lean`: plays recorded games again and compares every step.
- `trace/`: a small Rust program that records games from the engine.

## Proved

1. There are always 19 cards of each resource, in hands and bank together.
2. No hand, and not the bank, ever holds a negative number of cards.
3. Nobody wins outside their own turn or with fewer than ten points, and ten
   points on one's own turn end the game at once.

4. After a seven, nobody is asked for more cards than they hold.
5. The robber always moves to another tile.
6. The game never gets stuck: until somebody has won, there is a legal move.

The old winning rule is in there too, with a proof that it missed a win.

The proofs are about the Lean rules. The replay check is what ties them to the
engine, and that is evidence rather than proof.

## Not covered yet

Setup, development cards, trades between players, and
working out the longest road and largest militia. Those points are taken from
the engine. The replay skips such moves and counts how many it skipped.

It compares moves the engine offers and moves it accepts. What the engine does
to a position when it *refuses* a move is not visible here; the Rust test
`a_refused_action_leaves_the_position_alone` covers that.

## Running it

    ~/.elan/bin/lake build
    (cd trace && cargo build --release)
    trace/target/release/lean-trace 250 60 ../games > /tmp/games.txt
    .lake/build/bin/check /tmp/games.txt

The two numbers are how many bot games and random games to play.
