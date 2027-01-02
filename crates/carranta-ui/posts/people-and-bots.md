title: 750 games between our bots, and how two people compare
date: 2027-01-02
by: The Carranta team
summary: Our eight best bots played 750 games against each other. The three planners are far ahead of the rest. Diet Coke tops the standings and Locomotive is fifth, but the newest bots are harder to beat than that makes it look.
---
## In short

- **The three planners are clearly our strongest bots.** They won 525 of the 750 games. The best of them, the one that tries its plans out first, won 55%, where an even share is 25%.
- **Diet Coke is first in the standings,** ahead of every bot, with 17 wins in 39 games.
- **Locomotive is fifth,** right behind the planners and well ahead of the older bots, with 3 wins in 10 games.
- **The planners are the real test.** Diet Coke finished seven games against them, and a planner won six. Locomotive hasn’t met one yet.
- **Both places are uncertain.** They rest on 35 and 10 rated games. Each bot has at least 375.

## How we did it

None of our bots had played the ten games it takes to get a place in [the standings](/corpus). So we had the server play 750 games between eight of them, once.

- **Four different bots at every table.** No bot ever played a copy of itself.
- **The same number of games each.** In every round all eight were shuffled and split over two tables, so each played 375 games.
- **The normal game.** Same rules and same trading as when you play them.

## The bots

| Bot | Wins in 375 games | Win rate |
| --- | ---: | ---: |
| Planner v4, play-outs | 208 | 55.5% |
| Planner v4, race opening | 175 | 46.7% |
| Planner v4 | 142 | 37.9% |
| Racer 1798 | 54 | 14.4% |
| Trained 1798 | 52 | 13.9% |
| Trained 1905 | 46 | 12.3% |
| Trained 1159 | 44 | 11.7% |
| Trained 196 | 29 | 7.7% |

The planners [look at where their whole turn could lead](/blog/a-bot-that-plans-its-turn). The older ones don’t plan whole turns. Each step we added to the planner shows up here: opening by the race to ten points helped, and [trying its plans out](/blog/a-bot-that-tries-its-plans) helped again.

Below them, the gaps are small. Only Trained 196 is clearly behind on wins.

## Where the two people stand

People and bots now share one table in the standings:

<figure>
<div class="span" style="--c:#E8542F"><span>Diet Coke<small>35 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:58.3%;width:32.0%"></i><i class="at" style="left:74.3%"></i></span><b>36.0</b></div>
<div class="span" style="--c:#2CA7BA"><span>Planner, play-outs<small>376 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:62.3%;width:10.9%"></i><i class="at" style="left:67.7%"></i></span><b>33.7</b></div>
<div class="span" style="--c:#2CA7BA"><span>Planner, race opening<small>381 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:57.1%;width:10.3%"></i><i class="at" style="left:62.3%"></i></span><b>31.8</b></div>
<div class="span" style="--c:#2CA7BA"><span>Planner<small>375 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:56.3%;width:10.3%"></i><i class="at" style="left:61.4%"></i></span><b>31.5</b></div>
<div class="span" style="--c:#E8542F"><span>Locomotive<small>10 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:39.7%;width:40.0%"></i><i class="at" style="left:59.7%"></i></span><b>30.9</b></div>
<div class="span" style="--c:#6B5B4C"><span>Trained 1905<small>376 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:31.1%;width:10.3%"></i><i class="at" style="left:36.3%"></i></span><b>22.7</b></div>
<div class="span" style="--c:#6B5B4C"><span>Racer 1798<small>375 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:29.7%;width:10.3%"></i><i class="at" style="left:34.9%"></i></span><b>22.2</b></div>
<div class="span" style="--c:#6B5B4C"><span>Trained 1798<small>383 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:19.4%;width:10.3%"></i><i class="at" style="left:24.6%"></i></span><b>18.6</b></div>
<div class="span" style="--c:#6B5B4C"><span>Trained 1159<small>381 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:17.7%;width:10.9%"></i><i class="at" style="left:23.1%"></i></span><b>18.1</b></div>
<div class="span" style="--c:#6B5B4C"><span>Trained 196<small>380 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:17.1%;width:10.9%"></i><i class="at" style="left:22.6%"></i></span><b>17.9</b></div>
<figcaption>Skill in the standings on 2 January 2027. The bar is the skill plus and minus its uncertainty. The scale runs from 10 to 45, and the dashed line marks 25, where everybody starts.</figcaption>
</figure>

On this list, Diet Coke is the strongest player we have, and Locomotive is level with the planners. But the bars matter as much as the order. Diet Coke’s overlaps all three planners, and Locomotive’s reaches from just above the older bots to past Diet Coke.

## Diet Coke against the bots

Diet Coke has won 17 of 39 games, or 44%. Which bots were at the table makes a big difference:

| Diet Coke’s finished games | Games | Won by Diet Coke |
| --- | ---: | ---: |
| With a planner at the table | 7 | at most 1 |
| Without one | 28 | at least 16 |

Against the older bots and Jev, Diet Coke won more than half of the finished games, at tables where an even share is 25%. Against the planners it turned around: they won six of the seven. They also held most of the chairs in those games, 2.7 of the four on average, so they should win most of them even against an equal player. Seven games can’t settle it.

## Locomotive against the bots

All ten of Locomotive’s games were against older trained bots or [Jev](/blog/jev-and-luna), and Diet Coke was at nine of those tables.

| Locomotive’s games | Games | Wins | Finished second |
| --- | ---: | ---: | ---: |
| Against trained bots | 5 | 2 | 3 |
| Against Jev | 5 | 1 | 2 |

Locomotive never finished below second against the trained bots, counting shared places. Jev was harder: it won three of those five games, and Locomotive and Diet Coke won one each.

## Why first place may flatter people

A rating is worked out game by game, using what we knew **at the time**. When Diet Coke and Locomotive played, we knew little about the bots, so most counted as roughly average players, with a skill near 25.

The 750 games came afterwards. They showed that the older bots are weaker than that, between 18 and 23, and the planners stronger. Earlier results aren’t worked out again, so wins against the older bots still count as wins against average players. Diet Coke’s 36.0 is therefore probably too high, and Locomotive’s 30.9 may be too.

From now on this corrects itself, because the bots’ ratings are well known. Beating a planner will now earn a lot, and beating Trained 196 very little.

## What we can say

- **The older bots are beatable.** Both people rank well above them, and their results at the table agree.
- **We can’t yet say whether a person is better than the planners.** The standings say Diet Coke is. The seven games they finished together point the other way.
- **Locomotive against a planner is the game we’d most like to see.**

Since then, a planner that also [remembers the cards it has seen](/blog/a-bot-that-remembers-your-cards) has taken over the empty seats. If you think you can beat it, [start a game](/lobby).
