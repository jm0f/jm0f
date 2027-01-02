title: Looking further ahead didn’t make our bot stronger
date: 2026-12-31
by: The Carranta team
summary: We let our default bot play the whole opening out in its head, with every opponent looking ahead too. It beat its current self clearly, then gained nothing against other bots.
---
## In short

- **The idea:** before placing a settlement or road, the bot plays the rest of the opening out in its head, and assumes its opponents do the same.
- **It beat the current version.** It won 53.8% of 6,000 games, where 50% is even.
- **The gain didn’t carry over.** Against two other bots, it did as well as the current version: a difference of +0.1 points, with a margin of error from −1.1 to +1.3.
- **So the live bot stays as it is.** The likely reason is that the new version is good at predicting one particular opponent: itself.

## Why the opening

Every game of Carranta starts with the same phase. Each of the four players places two settlements and two roads, 16 placements in all. These choices are hard to undo, and they decide what you produce for much of the game.

The opening is also the only part of the game without luck. There are no dice yet and no hidden cards. The only unknown is what the other players will choose, so in principle a bot can think it through to the end.

Our default bot, [bot 1798](/blog/how-we-trained-the-bots), already does some of this. We wanted to know whether doing it more thoroughly would make it stronger, without any new training.

Carranta belongs to the same family of trading and settlement games as CATAN, so this may interest anyone working on a CATAN bot, or on AI that plans its turns in games like it. We haven’t tested ours against bots made for that game.

*CATAN is a trademark of CATAN GmbH, which has no connection with Carranta and hasn’t endorsed it.*

## Four ways to open

All four versions use the same trained network to judge positions. Only the way they plan the opening differs.

- **None** doesn’t play the opening out. It only looks at its own next placement or two.
- **Current** plays its 12 most promising spots out to the end. It expects everyone to take what looks best right now.
- **Every spot** does the same for all possible spots, not just 12.
- **Full** also follows every spot, and expects the other players to look ahead themselves.

In the full version, each imagined player follows its own 12 most promising spots to the end of the opening. The players imagined inside *that* plan take what looks best at once. Following every combination all the way down would take far too much computing.

## First result: a clear win

We played the versions against each other, two chairs each, for 6,000 games per pairing.

<figure>
<div class="span" style="--c:#2CA7BA"><span>Current<small>against none</small></span><span class="on"><i class="even" style="left:33.3%"></i><i class="from" style="left:27.5%;width:21.7%"></i><i class="at" style="left:38.3%"></i></span><b>50.6%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Every spot<small>against current</small></span><span class="on"><i class="even" style="left:33.3%"></i><i class="from" style="left:30.0%;width:5.0%"></i><i class="at" style="left:32.5%"></i></span><b>49.9%</b></div>
<div class="span" style="--c:#E8542F"><span>Full<small>against current</small></span><span class="on"><i class="even" style="left:33.3%"></i><i class="from" style="left:55.0%;width:20.8%"></i><i class="at" style="left:65.0%"></i></span><b>53.8%</b></div>
<div class="span" style="--c:#E8542F"><span>Full<small>against none</small></span><span class="on"><i class="even" style="left:33.3%"></i><i class="from" style="left:27.5%;width:21.7%"></i><i class="at" style="left:38.3%"></i></span><b>50.6%</b></div>
<figcaption>Share of games won by the first version named, with 95% intervals. The scale runs from 46% to 58%, and the dashed line marks 50%, an even result. Each pairing played the same 1,000 boards in all six seating orders.</figcaption>
</figure>

The full version beat the current one clearly. Following every spot made no measurable difference on its own, so what mattered was expecting the others to look ahead.

But one result didn’t fit. Against the version with no look-ahead, the full version won only 50.6%, no better than the current version did. If it really opened better, it should have gained there too.

## Second result: the gain disappears

We suspected that the full version was winning because it knew its opponent. The way it imagines other players is almost exactly how the current version plays, using the same network. Against that opponent, its predictions are very good.

So we tested both versions against two bots with different networks, 196 and 1905. These opponents look ahead as well, but they value spots differently. Before the main runs, we decided to switch only if the full version won clearly more across the two.

<figure>
<div class="span" style="--c:#2CA7BA"><span>Bot 196<small>6,000 games each</small></span><span class="on"><i class="even" style="left:50.0%"></i><i class="from" style="left:27.8%;width:26.3%"></i><i class="at" style="left:41.0%"></i></span><b>−1.1</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 1905<small>6,000 games each</small></span><span class="on"><i class="even" style="left:50.0%"></i><i class="from" style="left:46.2%;width:28.6%"></i><i class="at" style="left:60.6%"></i></span><b>+1.3</b></div>
<div class="span" style="--c:#E8542F"><span>Both together<small>12,000 games each</small></span><span class="on"><i class="even" style="left:50.0%"></i><i class="from" style="left:40.7%;width:20.1%"></i><i class="at" style="left:50.8%"></i></span><b>+0.1</b></div>
<figcaption>Change in bot 1798’s share of wins when it switches from the current version to the full one, in percentage points, with 95% intervals. The scale runs from −6 to +6, and the dashed line marks no change. Both versions played the same 1,000 new boards from the same chairs.</figcaption>
</figure>

| Opponent | Current | Full |
| --- | ---: | ---: |
| Bot 196 | 65.8% | 64.7% |
| Bot 1905 | 53.7% | 55.0% |

These are bot 1798’s shares of wins with each version: a little worse against one, a little better against the other, and both within the margin of error. Together they come out level.

## What we take from it

**Beating yourself isn’t the same as getting better.** Had we stopped after the first test, we would have put the full version live on the strength of a 6,000-game win. We made a similar mistake once before, when we chose a default bot without testing it against every rival.

**A plan is only as good as its guess about the others.** Thinking further ahead helps when you know how your opponents choose. When you don’t, the extra depth mostly works out the consequences of a wrong guess.

**It also costs more.** Games with two full versions took about nine times as much computing as games with two current ones: roughly 1.4 seconds instead of 0.15.

## What this doesn’t show

- **A small effect is still possible.** We can rule out a gain like the one in the first test, but not a change of about one point either way.
- **The explanation isn’t proven.** The results fit it, but we haven’t tested it directly.
- **We tested one bot against bots.** Another network might gain more, and we don’t know how the full version does against people.

## Recommendations for future research

- **Test the explanation.** Let the full version use its opponents’ real networks when it imagines them. If we’re right, the gain should come back.
- **Judge openings better.** Searching further didn’t help, so the next step may be a network that’s better at valuing a finished opening. That needs new training.
- **Learn how people open.** A model of how people place their settlements could make looking ahead more useful in real games.
- **Always test against strangers.** A new version should beat bots it wasn’t modelled on before it goes live.
