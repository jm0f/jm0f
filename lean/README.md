# The rules in Lean

A second, independent write-up of Carranta's rules, with proofs about every game
they allow, and a check that the real engine plays the same way.

- `Carranta/Island.lean`: the hexes, corners and edges.
- `Carranta/Roads.lean`: the longest road, and a proof that it is the longest.
- `Carranta/Rules.lean`: everything else, from the first settlement to the win.
- `Carranta/Statements.lean`: what is proved about every game. Start here.
- `Carranta/Proofs.lean`: the work behind it.
- `Check.lean`: plays recorded games again and compares every step.
- `trace/`: a small Rust program that records games from the engine.

## Proved

Of every position that can come up, from the empty board on, with any shuffle,
any dice and any moves the rules allow:

1. There are always 19 cards of each resource, in hands and bank together.
2. No hand, and not the bank, ever holds a negative number of cards.
3. Nobody wins outside their own turn or with fewer than ten points, and ten
   points on one's own turn end the game at once.
4. Nothing can be played once somebody has won.
5. After a seven, nobody is asked for more cards than they hold.
6. The robber always moves to another tile.
7. Whoever has the longest road has a route of five or more, and nobody has a
   longer one. The same goes for the largest militia, from three.
8. The 14 militia and the 5 cards worth a point are always all accounted for.
9. The game never gets stuck: until somebody has won, there is a legal move.

The old winning rule is in there too, with a proof that it missed a win.

## Compared, not proved

The proofs are about the Lean rules. The replay is what ties them to the engine,
and that is evidence rather than proof. It starts each game from the empty board,
compares every part of every position, the moves both sides allow there, and some
made-up offers. No move is skipped. Saved games played under the first revision of
the rules are left out, and named as they are: the Lean rules start at the second.

One difference is expected. The engine lists taking an offer whose maker can no
longer pay, and refuses when it is tried, since hiding it would give away the
maker's hand. `stale` in `Check.lean` says exactly when.

## Not covered

- How the island is laid out, the deck shuffled and the dice rolled. They are
  taken as they come.
- What the engine does to a position when it *refuses* a move. The Rust test
  `a_refused_action_leaves_the_position_alone` covers that, except for taking a
  stale offer, which is meant to remove it.
- That a game ever finishes. It need not: players can pass for ever.
- Turn clocks, chat and the rest of an online table.

## Running it

    ~/.elan/bin/lake build
    (cd trace && cargo build --release)
    trace/target/release/lean-trace 60 4 30 ../games > /tmp/games.txt
    .lake/build/bin/check /tmp/games.txt

The three numbers are how many bot games, random games and games with a lot of
trading between players to play. Ranges such as `60-120` split a long run.
