title: Proving the rules
date: 2027-01-01
by: The Carranta team
summary: We wrote the rules of Carranta a second time, in a language that checks proofs. Now some things are certain in every possible game, and one mistake in our software is fixed.
---
## In short

- **Our tests had missed a mistake about winning.** While writing [our rules page](/blog/the-rules), we saw that a player could start their turn with ten points without the software noticing. We fixed it, and then wondered what else the tests had missed.
- **So we wrote the rules again in Lean,** a language made for mathematical proofs. It only accepts a statement if the proof holds in every case.
- **Nine things are now proved** about every game our rules allow. Cards never vanish, for example, and the game never gets stuck.
- **Comparing it with our software turned up another mistake,** about the robber. That is fixed too.

## Why tests weren’t enough

A test plays some games and looks for trouble. Ours had played thousands. But a problem that needs an unusual position can hide for a long time, because nobody thinks of testing it.

A proof works differently. It doesn’t try games one by one. It shows that if a position is in order, then it is still in order after any move the rules allow. The empty board is in order, so every position after it is as well, however long the game and whatever the dice do.

## An example: winning

The rule is that you win as soon as you have ten points during your own turn. This is how it looks in Lean:

```
def claim (s : State) : State :=
  if winning ≤ points s s.turn
  then { s with phase := .over s.turn }
  else s
```

In words: take the position `s`. If the player whose turn it is has enough points to win, the same position comes back with the game over and that player as the winner. If not, nothing changes.

The rule itself was never the problem. The problem was **when** our software asked. It checked after you built or bought something, but not when your turn began. So if you reached ten points during somebody else’s turn, because somebody cut a rival’s road and the bonus came to you, you could start your own turn with ten points and no win.

Here is what we want to be true instead:

```
theorem ten_points_end_it
    (h : Played b s)
    (e : 10 ≤ points s s.turn) :
    s.phase = .over s.turn
```

In words: take any position that can come up in a real game. If the player whose turn it is has ten points or more, then the game is over and they have won.

**What it did.** For the rule as it is now, Lean accepts the proof. We also wrote down the old rule, and there it can’t be proved, because it’s false. Lean confirms this position against it:

1. Player 2 has four cities, which is 8 points, and the longest road, which is 2 more.
2. Player 1 ends their turn.
3. With the old rule, player 2’s turn begins with ten points and the game goes on. With the new rule, they win there and then.

We already knew about this mistake when we started. The difference is that we now know it’s gone from the rules, in every position and not only in the ones we tried.

## What is proved

In every game, whatever the shuffle, the dice and the moves:

- There are always 19 cards of each resource, in hands and bank together.
- Nobody ever has fewer than zero cards of anything, and nor does the bank.
- Nobody wins outside their own turn or with fewer than ten points, and ten points on your own turn end the game at once.
- Nothing can be played after somebody has won.
- After a 7, nobody is asked to give back more cards than they have.
- The robber always moves to a different hex.
- Whoever holds Longest Road has a route of at least 5, and nobody has a longer one. Whoever holds Largest Militia has played at least 3, and nobody has played more.
- None of the Militia or Victory Point cards ever goes missing.
- The game never gets stuck. Until somebody wins, there is always a move.

## Does our software follow the same rules?

The proofs are about the rules as written in Lean. The game you play runs on different code, so we compared the two.

We recorded 445 games: bots against each other, games played completely at random, games full of trading, and games saved on our own computers. Lean then played them all again, from the empty board to the end. At every step it checked the whole position, and whether both allow exactly the same moves.

| Compared | How many |
|---|--:|
| Moves | 217,685 |
| Lists of allowed moves | 435,843 |
| Made-up trade offers | 1,014,635 |
| Differences left | 0 |

To see whether this would catch a mistake at all, we put 15 wrong rules into the Lean version on purpose, one at a time. It caught every one.

## The mistake it found

When you move the robber next to an opponent, you have to rob somebody there. Our software always showed the right choices. But if it was asked directly to move the robber and rob nobody, it agreed.

While fixing that we found a second problem next to it. If you named somebody who couldn’t be robbed, the software refused, but the robber had already moved.

Neither could be done by clicking on the board. Both are fixed.

## What this doesn’t prove

- **Our software isn’t proved correct.** The comparison is strong evidence, but it only covers the games we played again.
- **The dice and the shuffling aren’t covered.** Lean takes them as they come.
- **It doesn’t say that every game ends.** If everybody passes for ever, it won’t.

## Look for yourself

Everything is public: [the rules, the proofs and the comparison](https://github.com/jm0f/jm0f/tree/main/lean). The file to start with is `Statements.lean`, which lists what is proved. If you’d rather read the rules in plain words, [they’re here](/blog/the-rules).
