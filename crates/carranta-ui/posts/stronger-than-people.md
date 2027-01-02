---
title: Our first bot that looks stronger than good human players
date: 2027-01-02
by: The Carranta team
summary: It remembers the cards it has seen, tries its plans out before choosing, and is now first in our standings. Here’s what it does on its turn, what it knows about you, and why we say “looks”.
---
## In short

- **It’s called Planner v4 · card memory,** and it’s first in [the standings](/corpus), ahead of every bot and both people with a place.
- **It plays its plans out before choosing.** It compares up to six ways to play its turn by playing the game on from each.
- **It remembers the cards it has seen.** At the start of a turn it knows an opponent’s exact hand 89% of the time, without peeking.
- **It’s small and quick.** Its neural network has 6,264 connections, and it spends at most about 0.7 seconds trying out plans for a move.
- **We say “looks stronger” because we haven’t proved it.** It hasn’t played a ranked game against a person yet.

## Why we think it’s stronger

| Player | Skill | Margin | Rated games |
| --- | ---: | ---: | ---: |
| **Planner v4, card memory** | **36.6** | ± 2.0 | 250 |
| Diet Coke, a person | 36.0 | ± 5.6 | 35 |
| Locomotive, a person | 30.9 | ± 7.0 | 10 |

*The standings on 2 January 2027.*

The lead over Diet Coke is far too small to settle anything by itself. Two other things point the same way:

- **The planners have beaten Diet Coke before.** Diet Coke finished [seven games against earlier planners](/blog/people-and-bots), and a planner won six. The planners did hold most of the chairs in those games, so they should have won most of them anyway.
- **This one beats those planners.** It won 52.3% of 4,800 games against the version without memory, where 50% is even. That version had beaten the planner before it.

Diet Coke’s rating may also be a little too high, because many of those games came before we knew how weak the older bots were.

Against that, two people aren’t “good human players” in general. We don’t know how the bot would do against a tournament player.

## What it does on its turn

**1. It makes a list of plans.** It follows its most promising moves up to three deep: a road, then a settlement, then a card, for example. A small neural network judges where each line ends, and up to six of the best go on the list.

**2. It deals out the cards it can’t see.** To play the game forward, it needs to know what everybody holds. It doesn’t, so it deals hands that fit everything it remembers, and shuffles the cards nobody has bought.

**3. It plays the game on.** From the end of each plan, a quicker version of the bot plays all four players until two more of the bot’s own turns have passed. Then the network judges the position. Every plan gets the same dice and the same hidden cards, so none wins by luck.

**4. It picks one.** The best three plans are played on 12 more times. The final score mixes those results with the network’s first guess, which counts as much as 15 play-outs.

<figure>
<svg viewBox="0 0 362 262" style="max-width:500px;margin:0 auto" role="img" aria-label="Six plans are each played forward 6 times. The best three are played forward 12 more times, and one plan is chosen.">
<text x="181" y="16" font-size="13" font-weight="600" text-anchor="middle" fill="#33261B">The position, as far as the bot can know it</text>
<line x1="181" y1="24" x2="31" y2="56" stroke="#DDD2BD" stroke-width="2"/>
<rect x="6" y="56" width="50" height="28" rx="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="1.5"/><text x="31" y="75" font-size="12" font-weight="400" text-anchor="middle" fill="#33261B">Plan 1</text>
<line x1="31" y1="84" x2="11" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="31" y1="84" x2="19" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="31" y1="84" x2="27" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="31" y1="84" x2="35" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="31" y1="84" x2="43" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="31" y1="84" x2="51" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="31" y1="158" x2="9" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="31" y1="158" x2="13" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="31" y1="158" x2="17" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="31" y1="158" x2="21" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="31" y1="158" x2="25" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="31" y1="158" x2="29" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="31" y1="158" x2="33" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="31" y1="158" x2="37" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="31" y1="158" x2="41" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="31" y1="158" x2="45" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="31" y1="158" x2="49" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="31" y1="158" x2="53" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="181" y1="24" x2="91" y2="56" stroke="#DDD2BD" stroke-width="2"/>
<rect x="66" y="56" width="50" height="28" rx="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="1.5"/><text x="91" y="75" font-size="12" font-weight="400" text-anchor="middle" fill="#33261B">Plan 2</text>
<line x1="91" y1="84" x2="71" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="91" y1="84" x2="79" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="91" y1="84" x2="87" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="91" y1="84" x2="95" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="91" y1="84" x2="103" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="91" y1="84" x2="111" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="181" y1="24" x2="151" y2="56" stroke="#DDD2BD" stroke-width="2"/>
<rect x="126" y="56" width="50" height="28" rx="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="1.5"/><text x="151" y="75" font-size="12" font-weight="400" text-anchor="middle" fill="#33261B">Plan 3</text>
<line x1="151" y1="84" x2="131" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="151" y1="84" x2="139" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="151" y1="84" x2="147" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="151" y1="84" x2="155" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="151" y1="84" x2="163" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="151" y1="84" x2="171" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="181" y1="24" x2="211" y2="56" stroke="#DDD2BD" stroke-width="2"/>
<rect x="186" y="56" width="50" height="28" rx="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="1.5"/><text x="211" y="75" font-size="12" font-weight="400" text-anchor="middle" fill="#33261B">Plan 4</text>
<line x1="211" y1="84" x2="191" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="211" y1="84" x2="199" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="211" y1="84" x2="207" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="211" y1="84" x2="215" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="211" y1="84" x2="223" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="211" y1="84" x2="231" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="211" y1="158" x2="189" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="211" y1="158" x2="193" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="211" y1="158" x2="197" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="211" y1="158" x2="201" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="211" y1="158" x2="205" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="211" y1="158" x2="209" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="211" y1="158" x2="213" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="211" y1="158" x2="217" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="211" y1="158" x2="221" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="211" y1="158" x2="225" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="211" y1="158" x2="229" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="211" y1="158" x2="233" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="181" y1="24" x2="271" y2="56" stroke="#DDD2BD" stroke-width="2"/>
<rect x="246" y="56" width="50" height="28" rx="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="1.5"/><text x="271" y="75" font-size="12" font-weight="400" text-anchor="middle" fill="#33261B">Plan 5</text>
<line x1="271" y1="84" x2="251" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="271" y1="84" x2="259" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="271" y1="84" x2="267" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="271" y1="84" x2="275" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="271" y1="84" x2="283" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="271" y1="84" x2="291" y2="122" stroke="#2CA7BA" stroke-width="1.5"/>
<line x1="271" y1="158" x2="249" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="271" y1="158" x2="253" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="271" y1="158" x2="257" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="271" y1="158" x2="261" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="271" y1="158" x2="265" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="271" y1="158" x2="269" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="271" y1="158" x2="273" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="271" y1="158" x2="277" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="271" y1="158" x2="281" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="271" y1="158" x2="285" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="271" y1="158" x2="289" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="271" y1="158" x2="293" y2="196" stroke="#2CA7BA" stroke-width="1.2"/>
<line x1="181" y1="24" x2="331" y2="56" stroke="#DDD2BD" stroke-width="2"/>
<rect x="306" y="56" width="50" height="28" rx="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="1.5"/><text x="331" y="75" font-size="12" font-weight="400" text-anchor="middle" fill="#33261B">Plan 6</text>
<line x1="331" y1="84" x2="311" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="331" y1="84" x2="319" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="331" y1="84" x2="327" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="331" y1="84" x2="335" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="331" y1="84" x2="343" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<line x1="331" y1="84" x2="351" y2="122" stroke="#DDD2BD" stroke-width="1.5"/>
<text x="181" y="144" font-size="12" font-weight="400" text-anchor="middle" fill="#6B5B4C">6 play-outs each, then the best three go on</text>
<text x="181" y="218" font-size="12" font-weight="400" text-anchor="middle" fill="#6B5B4C">12 more play-outs each, then one is left</text>
<rect x="246" y="230" width="50" height="28" rx="6" fill="#E8542F"/><text x="271" y="249" font-size="12" font-weight="600" text-anchor="middle" fill="#FFFFFF">Plan 5</text>
</svg>
<figcaption>How six plans become one. Every line is one play-out: two more of the bot’s own turns, with all four players moving.</figcaption>
</figure>

After its first move, it looks at the position again and starts over. So a plan is never a promise.

## A turn where it changed its mind

This is from a game we recorded, with the same bot in all four chairs. It had 9 points, one short of winning, and held two bricks, a wood, a wool, a wheat and an ore.

Its first idea was to build a road and buy a development card, which might have been the winning point. The play-outs preferred the road alone:

<figure>
<svg viewBox="0 0 362 244" style="max-width:500px;margin:0 auto" role="img" aria-label="Six plans with the network’s first guess, the average of the play-outs and the final verdict. Road, card: 88%, 86%, 87%. Road alone: 86%, 98%, 93%. Other road, card: 86%, 84%, 85%. Third road, card: 87%, 78%, 84%. Fourth road, card: 86%, 78%, 83%. Card alone: 86%, 74%, 83%.">
<text x="0" y="14" font-size="13" font-weight="600" text-anchor="start" fill="#33261B">Plan</text>
<text x="210" y="14" font-size="13" font-weight="600" text-anchor="middle" fill="#33261B">Chance of winning</text>
<text x="362" y="14" font-size="13" font-weight="600" text-anchor="end" fill="#33261B">Verdict</text>
<line x1="130.0" x2="130.0" y1="24" y2="222" stroke="#DDD2BD" stroke-dasharray="2 4"/><text x="130.0" y="238" font-size="11" font-weight="400" text-anchor="middle" fill="#6B5B4C">70%</text>
<line x1="183.3" x2="183.3" y1="24" y2="222" stroke="#DDD2BD" stroke-dasharray="2 4"/><text x="183.3" y="238" font-size="11" font-weight="400" text-anchor="middle" fill="#6B5B4C">80%</text>
<line x1="236.7" x2="236.7" y1="24" y2="222" stroke="#DDD2BD" stroke-dasharray="2 4"/><text x="236.7" y="238" font-size="11" font-weight="400" text-anchor="middle" fill="#6B5B4C">90%</text>
<line x1="290.0" x2="290.0" y1="24" y2="222" stroke="#DDD2BD" stroke-dasharray="2 4"/><text x="290.0" y="238" font-size="11" font-weight="400" text-anchor="middle" fill="#6B5B4C">100%</text>
<text x="0" y="47" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Road, card</text>
<line x1="130" x2="290" y1="42" y2="42" stroke="#DDD2BD"/>
<line x1="224.9" x2="214.4" y1="42" y2="42" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<circle cx="224.9" cy="42" r="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><circle cx="214.4" cy="42" r="7" fill="#2CA7BA"/>
<text x="362" y="47" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">87%</text>
<text x="0" y="80" font-size="13" font-weight="700" text-anchor="start" fill="#33261B">Road alone</text>
<line x1="130" x2="290" y1="75" y2="75" stroke="#DDD2BD"/>
<line x1="215.3" x2="279.0" y1="75" y2="75" stroke="#E8542F" stroke-width="3" opacity=".45"/>
<circle cx="215.3" cy="75" r="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><circle cx="279.0" cy="75" r="7" fill="#E8542F"/>
<text x="362" y="80" font-size="14" font-weight="700" text-anchor="end" fill="#33261B">93%</text>
<text x="0" y="113" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Other road, card</text>
<line x1="130" x2="290" y1="108" y2="108" stroke="#DDD2BD"/>
<line x1="216.9" x2="207.0" y1="108" y2="108" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<circle cx="216.9" cy="108" r="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><circle cx="207.0" cy="108" r="7" fill="#2CA7BA"/>
<text x="362" y="113" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">85%</text>
<text x="0" y="146" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Third road, card</text>
<line x1="130" x2="290" y1="141" y2="141" stroke="#DDD2BD"/>
<line x1="221.7" x2="170.9" y1="141" y2="141" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<circle cx="221.7" cy="141" r="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><circle cx="170.9" cy="141" r="7" fill="#2CA7BA"/>
<text x="362" y="146" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">84%</text>
<text x="0" y="179" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Fourth road, card</text>
<line x1="130" x2="290" y1="174" y2="174" stroke="#DDD2BD"/>
<line x1="213.2" x2="170.0" y1="174" y2="174" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<circle cx="213.2" cy="174" r="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><circle cx="170.0" cy="174" r="7" fill="#2CA7BA"/>
<text x="362" y="179" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">83%</text>
<text x="0" y="212" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Card alone</text>
<line x1="130" x2="290" y1="207" y2="207" stroke="#DDD2BD"/>
<line x1="217.5" x2="152.2" y1="207" y2="207" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<circle cx="217.5" cy="207" r="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><circle cx="152.2" cy="207" r="7" fill="#2CA7BA"/>
<text x="362" y="212" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">83%</text>
</svg>
<figcaption>One real decision. Open circles are the network’s first guess, filled ones the average of the play-outs. The verdict weighs both. The last three plans were dropped after six play-outs.</figcaption>
</figure>

The bot can’t explain itself, but the cards suggest a reason. Buying would have used up its wool, wheat and ore. By keeping them, it was one wood away from a settlement, and a settlement is a certain point.

It built the road and ended its turn. It went on to win the game.

In the three games we recorded, the play-outs changed its first choice in 73 of the 289 decisions where it used them, or one in four.

## What it remembers

**Your resources.** Almost every card moves in the open: what a roll pays, what a road costs, what changes hands in a trade. The bot follows all of it. Only a steal between two other players is hidden, so it then keeps a list of every set of hands that’s still possible, and how likely each one is. When somebody spends or offers a card, some of those drop out.

**Your development cards.** It can’t see them, but it remembers how long you’ve held each one. Most cards are played soon after they’re bought, and a Victory Point never is. So the longer you wait, the surer it gets:

<figure>
<svg viewBox="0 0 362 220" style="max-width:500px;margin:0 auto" role="img" aria-label="Chance that a hidden card is a Victory Point. new: 20%, 1 turns: 56%, 2 turns: 75%, 3 turns: 84%, 4 turns: 90%.">
<rect x="14" y="146.0" width="50" height="30.0" rx="4" fill="#2CA7BA"/>
<text x="39" y="138.0" font-size="14" font-weight="600" text-anchor="middle" fill="#33261B">20%</text>
<text x="39" y="194" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">new</text>
<rect x="84" y="91.9" width="50" height="84.1" rx="4" fill="#2CA7BA"/>
<text x="109" y="83.9" font-size="14" font-weight="600" text-anchor="middle" fill="#33261B">56%</text>
<text x="109" y="194" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">1</text>
<rect x="154" y="63.8" width="50" height="112.2" rx="4" fill="#2CA7BA"/>
<text x="179" y="55.8" font-size="14" font-weight="600" text-anchor="middle" fill="#33261B">75%</text>
<text x="179" y="194" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">2</text>
<rect x="224" y="49.7" width="50" height="126.3" rx="4" fill="#2CA7BA"/>
<text x="249" y="41.7" font-size="14" font-weight="600" text-anchor="middle" fill="#33261B">84%</text>
<text x="249" y="194" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">3</text>
<rect x="294" y="41.2" width="50" height="134.8" rx="4" fill="#E8542F"/>
<text x="319" y="33.2" font-size="14" font-weight="600" text-anchor="middle" fill="#33261B">90%</text>
<text x="319" y="194" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">4</text>
<line x1="4" x2="354" y1="176" y2="176" stroke="#6B5B4C"/>
<text x="181" y="214" font-size="12" font-weight="400" text-anchor="middle" fill="#6B5B4C">Turns the card could have been played, but wasn’t</text>
</svg>
<figcaption>How likely a hidden card is to be a Victory Point, if the bot knows nothing about the other cards.</figcaption>
</figure>

It also takes off the cards that have already been played, and the ones it holds itself. The odds come from watching our own bots, so somebody who likes to hold cards back could fool it.

**It forgets you after the game.** It doesn’t learn your habits, and it doesn’t know whether you’re a person or a bot.

[More on how the memory works](/blog/a-bot-that-remembers-your-cards).

## How it decides everything else

Only its own turn and the robber after a 7 get the full treatment. The rest is simpler:

| Decision | How it’s made |
| --- | --- |
| First settlements and roads | It works out which spots should reach ten points soonest |
| Playing a card before the roll | It averages over every total the dice could show |
| Making an offer | It looks at where its turn could lead if somebody says yes |
| Answering your offer | The network compares its position with and without the trade |

## Where its judgement comes from

Nobody told the network what a good position looks like. Its starting point was an older bot that had evolved by playing. We then showed it about 49,000 decisions, with several plans for each, and how well each plan did when it was played on. It learned to tell the better plans from the worse ones, and we repeated that for four rounds.

[How we trained it](/blog/a-bot-that-plans-its-turn) has the details, including the attempts that failed.

## Where you can still beat it

- **Trading.** It learned in games where players didn’t trade with each other, and its play-outs leave trades out too. This is probably its weakest spot.
- **The long game.** It looks two of its own turns ahead. Beyond that, it relies on the network’s judgement.
- **Surprises.** It expects everybody to play roughly the way it does.

Carranta belongs to the same family of trading and settlement games as CATAN, so this may interest anyone working on a CATAN bot, or on AI that plans its turns in games like it. We haven’t tested ours against bots made for that game.

*CATAN is a trademark of CATAN GmbH, which has no connection with Carranta and hasn’t endorsed it.*

## Help us find out

To drop the word “looks”, we need people to play it. [Start a game](/lobby), pick **Planner v4 · card memory**, and see whether you can prove us wrong.
