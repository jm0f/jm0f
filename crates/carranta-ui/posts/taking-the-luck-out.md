title: Taking the luck out of our test games
date: 2027-01-02
by: The Carranta team
summary: Poker researchers found a way to take the luck out of results, so that a test needs far fewer games. We tried it on our bots. It works, but it saves us only about a tenth of the boards.
---
## In short

- **Testing a bot takes thousands of games,** because so much of any one game is luck.
- **A method called AIVAT takes some of that luck out.** In one poker match, its authors needed 44 times fewer games.
- **For us it saves far less.** With our best version, 100 boards told us as much as 111 would have without it.
- **So we won’t use it to test our bots.** It might still be useful for telling you how lucky you were in a game.

## Why we wanted it

The steps we make now are small. A new bot might win 52 games in 100 against the old one, and to tell that apart from 50 we need thousands of games. When the bots [try their plans out](/blog/a-bot-that-tries-its-plans) before choosing, one such match takes hours.

Most of that effort goes into waiting for luck to even out. If we could work out how lucky each side was and subtract it, we could stop sooner.

## How it works

Three things in Carranta are pure chance: the dice, the card you steal and the development card you draw. Every time one of them comes up, we do this:

1. **Look at what happened.** A judge looks at the new position, with all cards face up, and gives each player a chance of winning.
2. **Look at everything that could have happened.** The judge does the same for every other roll or card, and we average them by how likely each one was.
3. **Call the difference luck.** Suppose your chance is 34% after the roll, and the average over all rolls was 30%. Then that roll gave you 4 points of luck.

At the end we add up each player’s luck and subtract it from their result.

The nice part is that **this can’t favour anybody, even if the judge is bad.** Good and bad luck always average out to zero, whatever the judge thinks. A bad judge just doesn’t help much, and can even make the result less certain.

This is the part of [AIVAT](https://arxiv.org/abs/1612.06915) that deals with chance. The full method also corrects for players who pick their moves at random with known odds, as poker bots do. Ours don’t, so we left that out.

## Three judges

The better the judge, the more luck it can take out. We tried three:

- **The planner’s own network,** the one our bot already uses to judge positions.
- **A new network taught from nothing,** on 2,400 games, to say who would go on to win. It soon began learning those games by heart.
- **The planner’s network with corrections,** taught on the same games. It only had to learn what the planner’s network gets wrong.

On games none of them had seen, each one predicted the winner better than the one before.

## What it saved

We tested all three judges on the same two small matches. In the first, two of a new planner played two of the current one, without trying their plans out. In the second, the new planner played alone against three of bot 1798.

The table shows how many extra boards the method was worth:

| Judge | 2 against 2 | 1 against 3 |
| --- | ---: | ---: |
| The planner’s network | +7% | +11% |
| Taught from nothing | +4% | −1% |
| **Planner’s, corrected** | **+11%** | **+11%** |

Here is what the best judge did to the results:

<figure>
<div class="span" style="--c:#6B5B4C"><span>Two against two<small>as played</small></span><span class="on"><i class="from" style="left:22.7%;width:20.3%"></i><i class="at" style="left:32.7%"></i></span><b>54.8%</b></div>
<div class="span" style="--c:#E8542F"><span>Two against two<small>luck taken out</small></span><span class="on"><i class="from" style="left:23.3%;width:19.0%"></i><i class="at" style="left:32.7%"></i></span><b>54.8%</b></div>
<div class="span" style="--c:#6B5B4C"><span>Alone against three<small>as played</small></span><span class="on"><i class="from" style="left:44.0%;width:42.7%"></i><i class="at" style="left:65.3%"></i></span><b>64.6%</b></div>
<div class="span" style="--c:#E8542F"><span>Alone against three<small>luck taken out</small></span><span class="on"><i class="from" style="left:43.0%;width:40.7%"></i><i class="at" style="left:63.3%"></i></span><b>64.0%</b></div>
<figcaption>Share of games won by the new planner, with the margin of error as a bar. The scale runs from 45% to 75%. An even share is 50% for two against two and 25% alone against three. The bars with the luck taken out are only slightly shorter.</figcaption>
</figure>

The results hardly move, which is how it should be. But the margins hardly shrink either. A match of three hours would be about 20 minutes shorter.

## Why it saves so little

We see two likely reasons:

- **We already cancel some of the luck.** We play every board several times with the bots in different seats, so a good seat helps both sides. Counting every game by itself, the best judge was worth 31% more games in two against two, rather than 11%. Alone against three that made no such difference: it was worth 9%.
- **A game is hard to call.** Even our best judge is often unsure who will win until late. Luck it doesn’t recognise stays in the result.

A better judge might save a little more. But each of ours predicted the winner better than the last, and the saving stayed small.

## How sure we are

These were small matches: 600 games on 100 boards for the first, and 240 games on 60 boards for the second. They were there to test the method, not to say how strong the new planner is. The percentages are rough, and another set of boards would give somewhat different ones. But a saving anywhere near poker’s looks very unlikely.

## What’s next

For testing bots, we’ll go on playing lots of games.

For people it could be different. You play each game only once, and after a narrow defeat you might like to know whether the dice were against you. The same sums could tell you, once the game is over and every card can be shown. We haven’t built that, and we’d have to try it on real lobby games first.

Until then, [start a game](/lobby) and blame the dice as usual.
