title: See how lucky you were
date: 2027-01-02
by: The Carranta team
summary: The report of a finished game now has a Luck section. It shows how much the dice, steals and development cards changed each player’s chance of winning, and when it mattered most.
---
## In short

- **Every finished four-player game now shows each player’s luck,** including games you’ve already played.
- **It’s counted in chances of winning.** A lucky roll might add 5%, and an unlucky one might take 5% away.
- **It names the moments.** You can see the one roll, steal or card that helped or hurt you most.
- **It doesn’t change your rating.** It’s there to read after the game.

To find it, open a game’s report and pick **Summary**, then **Luck**.

## What it looks like

This is from one of our test games, where Ada won:

| Player | All luck | Dice | Steals | Cards |
| --- | ---: | ---: | ---: | ---: |
| Ada, 1st | **+28.9%** | +24.5% | +1.3% | +3.1% |
| Odd, 2nd | **−6.7%** | +2.3% | +0.5% | −9.5% |
| Bram, 3rd | **−4.6%** | −11.5% | +3.8% | +3.1% |
| Ines, 4th | **−17.6%** | −15.4% | −5.6% | +3.3% |

Ada had the best luck at the table, nearly all of it from the dice. The biggest moment was turn 73, when Ada rolled a 10 that added 8% to their chance of winning.

What one player gains, the others lose, so each column adds up to zero, apart from rounding.

## How we work it out

After every roll, steal and development card, a program estimates each player’s chance of winning. It makes the same estimate for everything else that could have come up, and takes the average. The difference is luck.

So luck here isn’t the same as getting many cards. A 10 that pays you two wheat is worth a lot if it gets you a city, and little if you can’t use it. A roll can even help you by paying nobody, if somebody else was about to win.

Only chance counts. Being robbed is another player’s decision, so it isn’t bad luck. Which card they drew from your hand is.

This comes from a method made for poker, and we first tried it for testing our bots. [Taking the luck out of our test games](/blog/taking-the-luck-out) explains it in more detail.

## Does the luckiest player win?

Often, but not always. In 600 games between our bots:

- **The luckiest player won 57% of the games.** If luck didn’t matter, it would be about 25%.
- **29% of the winners had bad luck** over the whole game.
- **Most players’ luck was modest.** For 8 out of 10, it came to between −22% and +25%.

Over many games it evens out. Strong bots weren’t luckier than weak ones, which is a good sign that we’re measuring luck and not skill.

## How far to trust it

- **The chances are estimates.** The program learned from games between bots, and we’ve checked it on only a few games with people. It may misjudge a plan that bots never try. Trust a big swing more than a small one.
- **Totals can get large.** A long game has more than a hundred rolls, and every swing is added up. One player in an old test game collected +82% and still came second.
- **It only appears once the game is over,** because the program looks at everybody’s hidden cards.
- **It needs four players.** It hasn’t learned games with three.

## Why it isn’t in the ratings

We looked at that too. Taking the luck out would make ten games tell us about as much as eleven do now. That’s too little to make [the ratings](/blog/how-we-rank-players) harder to understand.

So your rating still depends only on where you finish. But next time you lose by a point, you can check whether the dice really were against you. [Start a game](/lobby) and find out.
