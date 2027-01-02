title: Claude reads less but thinks more, so a game costs the same
date: 2027-01-02
by: The Carranta team
summary: We tried to make Claude cheaper by showing it only the current position, not the whole game so far. It won its first game that way. But reading was never the expensive part. Thinking is, and Claude did more of it.
---
## In short

- **Claude now reads far less.** It sees the current position and its own notes, not the whole game so far. That cut the text it handles, counted in tokens, to a twelfth.
- **It still costs about the same.** Reading is cheap and thinking is expensive, and Claude did 3.6 times as much thinking and writing. A turn costs about 12 cents, against 11 before.
- **It got slower.** Claude needed 37 seconds per turn of the game, up from 12. Jev needs about 23 seconds for a whole game.
- **It won, and played some fine turns.** Opus 5.6 Extreme beat three copies of our best bot, 10 points to 6, 5 and 4.
- **It was also lucky.** We used AIVAT to take the luck out. Without it, this win counts as 72 out of 100, and the ten games by Opus 5.6 Medium come to an even share.

## What we changed

In [our first games with Claude](/blog/claude-at-the-table), each game was one long conversation. At every step, Claude read the whole game again, along with a lot of instructions that had nothing to do with Carranta. [That made it expensive](/blog/what-a-game-costs).

The new version does three things differently:

- **It starts fresh every turn.** Claude gets short rules, the board, the full position and what has happened since it last looked.
- **It keeps notes.** They’re at most 150 words, and the only thing it remembers between turns. It can also ask for the full record of the game.
- **It can send several moves at once,** such as a list of offers to try in order. It still decides every trade itself.

We tried it with Opus 5.6 Extreme, the same model as Opus 5.6 Medium but told to think harder. It took over a game just after the opening and played it to the end.

## What it saved, and what it didn’t

| Opus 5.6 Extreme, per turn of the game | Before | New version | Change |
| --- | ---: | ---: | ---: |
| Tokens in total | 246,000 | 19,900 | 12 times fewer |
| Written and thought by Claude | 1,100 | 4,100 | 3.6 times more |
| Cost at list prices | 10.6 cents | 12.0 cents | 13% more |
| Claude’s time | 12 seconds | 37 seconds | 3 times longer |

A turn here is anybody’s turn, since Claude also answers offers when others play. The opening isn’t included. “Before” is the average of ten games that we paused partway, so the comparison is a rough one.

**Reading was never the expensive part.** Text that Claude has read before costs a hundredth of what it writes. We removed nearly all of the cheap part, and the expensive part grew.

**The likely reason is that Claude forgets.** Each turn it has to work out the position and everybody’s cards again. Two thirds of its writing and thinking went into other players’ turns, often only to answer an offer.

### What’s left to pay for

From the end of the opening, the game cost $5.39 at list prices:

| | Tokens | Cost | Share |
| --- | ---: | ---: | ---: |
| Thinking and answers | 184,000 | $3.67 | 68% |
| New text, such as each position | 202,000 | $1.62 | 30% |
| Text read again | 508,000 | $0.10 | 2% |

Further savings have to come from the thinking. Our next idea is one conversation per round instead of per turn, so that Claude can build on what it has just worked out.

## Cost and speed compared

| Player | Cost per game | Time per decision | Time per game |
| --- | ---: | ---: | ---: |
| [Planner v4 with play-outs](/blog/a-bot-that-tries-its-plans), our best bot | under 0.1 cents | up to about 1 second | about 7 seconds |
| Jev | 2.2 cents | 0.2 seconds | about 23 seconds |
| Opus 5.6 Medium, first version | $4.74 | 3.6 seconds | 6 minutes |
| Opus 5.6 Extreme, new version | about $5.80 | 23 seconds | 28 minutes |

These are the player’s own thinking times, without waiting for others. They come from different tests:

- **The bot’s** time per game is our server’s processor time shared between three bots, so it’s a rough upper figure.
- **Jev’s** is its 0.19 seconds per decision, measured in [an earlier test](/blog/jev-and-luna), times the decisions it made in an average game against our planners.
- **Claude’s** is the average time we waited for an answer. The longest took 90 seconds. Its game was also short: 45 turns, where Medium’s averaged 65. Its cost includes an estimate for the opening.

People at the table would notice the difference. Our bots and Jev answer almost at once. Waiting 23 seconds for each answer would make the new version hard work to play against.

## How well did it play?

One game can’t tell us how strong a player is, but it can show how it plays. We went through every decision.

### What it did well

- **It had a plan and kept to it.** In its first notes it chose a spot with a port that trades two wheat for any card, because it expected lots of wheat. It settled there on turn 17 and used the port six times.
- **It saved up for big turns.** On turn 29 it built two cities and bought a development card at once. On turn 41 it made four swaps at the port, built two roads and a settlement, and took Longest Road. That took it from 6 points to 9, and it had written the whole sequence in one answer.
- **It thought about its opponents.** It kept a count of their likely cards and noted whom not to help. Once it held Longest Road, it reminded itself not to sell brick or wood to the two bots that were one road short.

### What it did less well

- **It helped a rival.** On turn 16 it gave Ines, one of the bots, a brick and a wheat for a wool. Ines built a second city straight away. Claude’s own notes had warned against giving Ines wheat, although by its count Ines may have had enough for the city already.
- **It haggled a lot for little.** It made 93 offers and completed 18 trades. On turn 33 it tried offer after offer in four answers in a row, without a single deal.
- **It took risks with a full hand.** Before its big turn it held up to 11 cards during other players’ turns. A 7 would have cost it half of them.

## Taking the luck out with AIVAT

AIVAT is a method made for poker. After every roll, steal and development card, a judge compares each player’s chance of winning with the average of everything that could have come up. The difference is luck. Subtract it from the result, and you get a fairer one. [Here’s how it works](/blog/taking-the-luck-out), and it’s also behind [the Luck section](/blog/how-lucky-were-you) in every finished game’s report.

### The leaner Claude’s win

| Extreme’s luck | Change in its chance of winning |
| --- | ---: |
| Dice | +5.5 |
| Steals | +4.2 |
| Development cards | +18.0 |
| **All luck** | **+27.7** |

A win counts as 100, so without the luck this one counts as 72. That’s far above 25, an even share: Claude was lucky, but it also played its way into the lead.

The cards helped most, because two of the three it bought were Victory Points. The last one won the game. Claude needed one more point, bought a card, and had a 1 in 4 chance of it being the right one. It was well ahead by then, so it might have won a few turns later anyway.

Being robbed doesn’t count as bad luck here, because it’s another player’s choice. The bots took a card from Claude five times, and the robber stood on its land for 71% of the game.

### All eleven games

| Game | Result | Luck | Without the luck |
| --- | ---: | ---: | ---: |
| Extreme, new version | won | +27.7 | 72 |
| Medium 1 | lost | −11.2 | 11 |
| Medium 2 | lost | −2.8 | 3 |
| Medium 3 | lost | +6.0 | −6 |
| Medium 4 | won | +7.7 | 92 |
| Medium 5 | won | +37.9 | 62 |
| Medium 6 | lost | −4.4 | 4 |
| Medium 7 | won | +40.5 | 60 |
| Medium 8 | lost | −15.2 | 15 |
| Medium 9 | lost | −5.1 | 5 |
| Medium 10 | lost | +4.5 | −5 |
| **Medium, average** | **30** | **+5.8** | **24** |

A single game can fall below 0, when a player loses in spite of good luck.

**Medium comes out at an even share.** It won 30% of its games, but had good luck in all three wins. Without the luck it’s at 24%, almost exactly the 25% you’d expect from a player as strong as our bot.

**AIVAT narrows the range, but not enough.** The margin of error shrinks from 35 points either way to 25. Medium could still be clearly weaker or clearly stronger than our bot.

**Extreme’s 72 is one game.** It looks good next to Medium’s average, but Medium had a 92 as well. We can’t say yet whether Extreme is stronger.

The judge learned from games between our bots, so it may misjudge positions that Claude would play differently. AIVAT doesn’t change anybody’s rating.

## Which player for what?

- **For a seat at your table:** our own bots. They’re strong, quick and cost next to nothing.
- **For hundreds of test games:** our bots or Jev.
- **For seeing how a general model thinks:** Claude. It explains its plans in plain words, which none of the others do.

Nine more of Extreme’s games are waiting. It needs ten for a place in [the standings](/corpus).

*Claude helped with this post too: it built the new version, ran the game, collected the numbers and wrote this with us.*
