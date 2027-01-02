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

## What AIVAT means

AIVAT stands for **action-informed value assessment tool**. It was [made for poker](https://arxiv.org/abs/1612.06915), and the name says what it does:

- **Value assessment:** it works out how well a player did, which isn’t the same as whether they won.
- **Action-informed:** it looks at the players’ moves as well as the cards. Good poker bots pick some moves at random, with known odds, and that is luck too.

Our bots don’t pick their moves like that, so there was nothing to correct there. We built only the part that deals with chance.

## How it works

Three things in Carranta are pure chance: the dice, the card you steal and the development card you draw. Every time one of them comes up, we do this:

1. **Look at what happened.** A judge looks at the new position, with all cards face up, and gives each player a chance of winning.
2. **Look at everything that could have happened.** The judge does the same for every other roll or card, and we average them by how likely each one was.
3. **Call the difference luck.** If your chance is now higher than that average, you were lucky, and if it’s lower, you weren’t.

At the end we add up each player’s luck and subtract it from their result. Here’s how that went for one player:

<figure>
<svg viewBox="0 0 362 344" style="max-width:500px;margin:0 auto" role="img" aria-label="Top: a player’s chance of winning after each possible roll. The average, weighted by how many ways each roll comes up, is 52%. It rolled a 10, which made it 62%: 10 points of luck. Bottom: the player won the game, counted as 100%. 44 points were luck, which leaves 56%.">
<text x="0" y="14" font-size="13" font-weight="600" text-anchor="start" fill="#33261B">One roll: chance of winning after each number</text>
<line x1="36" x2="362" y1="155.6" y2="155.6" stroke="#DDD2BD"/>
<text x="0" y="160.1" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">50%</text>
<line x1="36" x2="362" y1="112.6" y2="112.6" stroke="#DDD2BD"/>
<text x="0" y="117.1" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">55%</text>
<line x1="36" x2="362" y1="69.6" y2="69.6" stroke="#DDD2BD"/>
<text x="0" y="74.1" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">60%</text>
<line x1="58" x2="58" y1="136.7" y2="151.3" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<line x1="86.5" x2="86.5" y1="136.7" y2="165.9" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<line x1="115" x2="115" y1="136.7" y2="166.8" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<line x1="143.5" x2="143.5" y1="136.7" y2="130.7" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<line x1="172" x2="172" y1="136.7" y2="154.7" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<line x1="200.5" x2="200.5" y1="136.7" y2="143.6" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<line x1="229" x2="229" y1="136.7" y2="147.0" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<line x1="257.5" x2="257.5" y1="136.7" y2="123.8" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<line x1="286" x2="286" y1="136.7" y2="48.1" stroke="#E8542F" stroke-width="3" opacity=".45"/>
<line x1="314.5" x2="314.5" y1="136.7" y2="115.2" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<line x1="343" x2="343" y1="136.7" y2="171.1" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<line x1="36" x2="362" y1="136.7" y2="136.7" stroke="#6B5B4C" stroke-width="2" stroke-dasharray="5 4"/>
<circle cx="58" cy="151.3" r="6" fill="#2CA7BA"/>
<text x="58" y="212" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">2</text>
<text x="58" y="230" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">1</text>
<circle cx="86.5" cy="165.9" r="6" fill="#2CA7BA"/>
<text x="86.5" y="212" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">3</text>
<text x="86.5" y="230" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">2</text>
<circle cx="115" cy="166.8" r="6" fill="#2CA7BA"/>
<text x="115" y="212" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">4</text>
<text x="115" y="230" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">3</text>
<circle cx="143.5" cy="130.7" r="6" fill="#2CA7BA"/>
<text x="143.5" y="212" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">5</text>
<text x="143.5" y="230" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">4</text>
<circle cx="172" cy="154.7" r="6" fill="#2CA7BA"/>
<text x="172" y="212" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">6</text>
<text x="172" y="230" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">5</text>
<circle cx="200.5" cy="143.6" r="6" fill="#2CA7BA"/>
<text x="200.5" y="212" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">7</text>
<text x="200.5" y="230" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">6</text>
<circle cx="229" cy="147.0" r="6" fill="#2CA7BA"/>
<text x="229" y="212" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">8</text>
<text x="229" y="230" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">5</text>
<circle cx="257.5" cy="123.8" r="6" fill="#2CA7BA"/>
<text x="257.5" y="212" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">9</text>
<text x="257.5" y="230" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">4</text>
<circle cx="286" cy="48.1" r="8" fill="#E8542F"/>
<text x="286" y="212" font-size="13" font-weight="700" text-anchor="middle" fill="#E8542F">10</text>
<text x="286" y="230" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">3</text>
<circle cx="314.5" cy="115.2" r="6" fill="#2CA7BA"/>
<text x="314.5" y="212" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">11</text>
<text x="314.5" y="230" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">2</text>
<circle cx="343" cy="171.1" r="6" fill="#2CA7BA"/>
<text x="343" y="212" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">12</text>
<text x="343" y="230" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">1</text>
<text x="0" y="212" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">Roll</text>
<text x="0" y="230" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">Ways</text>
<text x="48" y="109.68" font-size="13" font-weight="600" text-anchor="start" fill="#33261B">Average: 52%</text>
<text x="272" y="53.1" font-size="13" font-weight="700" text-anchor="end" fill="#E8542F">It rolled a 10: 62%</text>
<text x="277" y="96.1" font-size="13" font-weight="400" text-anchor="end" fill="#E8542F">10 points of luck</text>
<text x="0" y="262" font-size="13" font-weight="600" text-anchor="start" fill="#33261B">The whole game: it won, which counts as 100%</text>
<rect x="0" y="274" width="202.1" height="30" rx="4" fill="#2CA7BA"/><rect x="204.1" y="274" width="157.9" height="30" rx="4" fill="#E8542F"/>
<text x="101.541" y="324" font-size="13" font-weight="700" text-anchor="middle" fill="#33261B">56% left</text>
<text x="101.541" y="341" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">what we count</text>
<text x="282.541" y="324" font-size="13" font-weight="700" text-anchor="middle" fill="#33261B">44 points of luck</text>
<text x="282.541" y="341" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">what we take out</text>
</svg>
<figcaption>A real turn from a test game, as our best judge sees it. “Ways” is how many of the 36 throws of two dice give that number, so a 7 weighs six times as much as a 2. The 10 brought two wheat and a wool, which with the ore the player already held was enough for a city. Over the whole game, that player’s luck with dice, steals and cards added up to 44 points.</figcaption>
</figure>

So this win counts for about half a game, because luck did much of the work. In the same way, a player who loses after bad luck gets some credit.

## A little theory

Statisticians call this idea a **control variate**. You want to measure something noisy, like how good a player is. You can also measure part of the noise, and you know what it comes to on average. So you subtract it: the average stays the same, but the noise shrinks.

Here the noise is luck, and its average is zero:

```
fair result = result − all luck

luck = chance after it happened
     − average over all outcomes
```

### Why a bad judge can’t cheat

Say a move comes down to a coin flip. Here are two judges, one sensible and one hopeless:

| Judge | Heads | Tails | Average | Luck |
| --- | ---: | ---: | ---: | ---: |
| Sensible | 60% | 40% | 50% | +10 or −10 |
| Hopeless | 90% | 80% | 85% | +5 or −5 |

The hopeless judge is far too optimistic, but that cancels out, because the same judge makes both estimates. Its luck still averages zero. This works for any judge, as long as we know the odds of each outcome. For dice and shuffled cards we do.

So **a bad judge can’t favour anybody.** It just removes less noise, or even adds some. A good judge removes more.

### What less noise is worth

The number of games you need grows with the **square** of the noise. Halve the noise and you need a quarter of the games. In the poker match, AIVAT cut it by 85%, and 1 ÷ 0.15² is about 44. That’s where the 44 times comes from.

### What the full method adds

AIVAT grew out of two older poker methods, [as its authors explain](https://arxiv.org/abs/1612.06915). It combines three things:

1. **Luck from chance,** as described above. On its own, this is an earlier method from 2009 called MIVAT.
2. **Luck in a player’s own moves.** If you know a bot bets 70% of the time in some spot, whether it bet this time is luck too, and you can treat it like a dice roll.
3. **Hands the player could have held.** If a bot would have played several hands the same way, you can average over all of them instead of counting only the one it was dealt.

With a perfect judge, and if you know how every player picks their moves, the luck can disappear completely in some games. Every game would then give the same answer.

We use only the first part, so strictly speaking ours is MIVAT. The second has nothing to work on, because our bots don’t pick moves by known odds. We haven’t tried the third.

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

For people it’s different. You play each game only once, and after a narrow defeat you might like to know whether the dice were against you. The same sums can tell you, once the game is over and every card can be shown. That’s now part of every four-player game’s report: [see how lucky you were](/blog/how-lucky-were-you).

So [start a game](/lobby) and find out whether you can blame the dice.
