title: A bot that tries its plans before choosing
date: 2027-01-01
by: The Carranta team
summary: Our planner used to pick the plan that looked best. Now it first plays its best plans forward, several times each, to see how they turn out. That made it stronger without any new training, and it became our default bot.
---
## In short

- **Our planner now tries its plans out.** On its own turn it takes up to six plans, plays each one forward several times, and uses the results to choose.
- **That made it stronger.** It won 53.4% of 1,200 games against the previous default, where 50% is even. Alone against three older bots, it won 4 to 5 more games in every 100.
- **It needed no new training.** The network is the same one as before. Only the way it’s used has changed.
- **It doesn’t peek.** It can’t see your cards, so it guesses them afresh for every try.
- **It takes at most about a second,** and usually much less. Bots already pause between moves, so you’ll rarely notice.

You’ll find it in the lobby as **Planner v4 · play-outs**. Since then, a version that also [remembers the cards it has seen](/blog/a-bot-that-remembers-your-cards) has taken over the empty seats.

## Training had stopped helping

[Our planner](/blog/a-bot-that-plans-its-turn) looks at where its whole turn could lead. It lists its best plans, and a small neural network judges the position at the end of each one.

It learned that judgement from play-outs: we took a plan, played the game on for a few turns many times over, and saw how often it worked out. After four rounds of this, training stopped paying off. We fixed a flaw in how the play-outs shuffled the cards nobody had bought yet, and tried twice more. The new networks won 51.3% and 52.1% against the old one, too close to even to call either a real gain.

So we tried something else. If play-outs are good enough to teach the bot, why not let it use them during the game?

The idea is an old one. Backgammon programs have done it for decades, and [Tesauro and Galperin](https://arxiv.org/abs/2501.05407) found that it could cut their players’ errors to a fifth or less.

Carranta belongs to the same family of trading and settlement games as CATAN, so this may interest anyone working on a CATAN bot, or on AI that plans its turns in games like it. We haven’t tested ours against bots made for that game.

*CATAN is a trademark of CATAN GmbH, which has no connection with Carranta and hasn’t endorsed it.*

## What it does on its turn

1. **List the plans.** The planner finds up to six good ways to play the turn, as before, and drops any that look hopeless.
2. **Play each one forward 6 times,** until two more of its own turns have passed. All four players are played by a quicker version of the planner.
3. **Play the best three forward 12 more times.**
4. **Weigh the results against its first impression.** The network’s own opinion counts as much as 15 play-outs, so one lucky streak can’t decide the turn.

Every plan meets the same dice and the same hidden cards, so none of them wins by having better luck than the others.

Here’s a turn where it changed its mind. All four players had 6 points, and the bot held three bricks, three wood, a wheat and an ore:

<figure>
<svg viewBox="0 0 362 294" style="max-width:500px;margin:0 auto" role="img" aria-label="Six plans for one turn, each with the network’s first guess, the average of its play-outs and the final verdict. Road, road: 47%, 49%, 48%. Road, get wool, card: 43%, 60%, 53%. Other road, get wool, card: 43%, 50%, 45%. Get wool, card: 42%, 55%, 46%. Get wool, settlement: 41%, 60%, 52%. Get wool, get ore, card: 40%, 54%, 44%.">
<text x="0" y="14" font-size="13" font-weight="600" text-anchor="start" fill="#33261B">Plan</text><text x="204" y="14" font-size="13" font-weight="600" text-anchor="middle" fill="#33261B">Chance of winning</text><text x="362" y="14" font-size="13" font-weight="600" text-anchor="end" fill="#33261B">Verdict</text>
<text x="0" y="51" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Road, road</text>
<line x1="118" x2="290" y1="46" y2="46" stroke="#DDD2BD"/>
<line x1="189.3" x2="197.7" y1="46" y2="46" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<circle cx="189.3" cy="46" r="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><circle cx="197.7" cy="46" r="7" fill="#2CA7BA"/>
<text x="362" y="51" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">48%</text>
<text x="0" y="85" font-size="13" font-weight="600" text-anchor="start" fill="#33261B">Road, get wool,</text><text x="0" y="100" font-size="13" font-weight="600" text-anchor="start" fill="#33261B">card</text>
<line x1="118" x2="290" y1="88" y2="88" stroke="#DDD2BD"/>
<line x1="164.5" x2="263.4" y1="88" y2="88" stroke="#E8542F" stroke-width="3" opacity=".45"/>
<circle cx="164.5" cy="88" r="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><circle cx="263.4" cy="88" r="7" fill="#E8542F"/>
<text x="362" y="93" font-size="14" font-weight="700" text-anchor="end" fill="#33261B">53%</text>
<text x="0" y="127" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Other road, get</text><text x="0" y="142" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">wool, card</text>
<line x1="118" x2="290" y1="130" y2="130" stroke="#DDD2BD"/>
<line x1="164.0" x2="202.9" y1="130" y2="130" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<circle cx="164.0" cy="130" r="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><circle cx="202.9" cy="130" r="7" fill="#2CA7BA"/>
<text x="362" y="135" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">45%</text>
<text x="0" y="177" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Get wool, card</text>
<line x1="118" x2="290" y1="172" y2="172" stroke="#DDD2BD"/>
<line x1="158.6" x2="230.4" y1="172" y2="172" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<circle cx="158.6" cy="172" r="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><circle cx="230.4" cy="172" r="7" fill="#2CA7BA"/>
<text x="362" y="177" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">46%</text>
<text x="0" y="211" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Get wool,</text><text x="0" y="226" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">settlement</text>
<line x1="118" x2="290" y1="214" y2="214" stroke="#DDD2BD"/>
<line x1="152.9" x2="264.0" y1="214" y2="214" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<circle cx="152.9" cy="214" r="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><circle cx="264.0" cy="214" r="7" fill="#2CA7BA"/>
<text x="362" y="219" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">52%</text>
<text x="0" y="253" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Get wool, get</text><text x="0" y="268" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">ore, card</text>
<line x1="118" x2="290" y1="256" y2="256" stroke="#DDD2BD"/>
<line x1="148.2" x2="225.7" y1="256" y2="256" stroke="#2CA7BA" stroke-width="3" opacity=".45"/>
<circle cx="148.2" cy="256" r="6" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><circle cx="225.7" cy="256" r="7" fill="#2CA7BA"/>
<text x="362" y="261" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">44%</text>
<text x="118" y="288" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">35%</text><text x="204" y="288" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">50%</text><text x="290" y="288" font-size="13" font-weight="400" text-anchor="end" fill="#6B5B4C">65%</text>
</svg>
<div class="hexkey"><span style="--c:#FBF7EF">The network’s first guess</span><span style="--c:#2CA7BA">Average of the play-outs</span><span style="--c:#E8542F">The same, for the plan it chose</span></div>
<figcaption>A real turn from a test game. “Get” means trading with the bank or a port, and “card” means buying a development card. The network liked building two roads best. But trading some wood for wool and buying a card did better when played forward, so the bot did that instead. The verdict combines both: three of the plans were played forward 18 times, and the others 6 times.</figcaption>
</figure>

In the games we looked at, the play-outs changed the plan in 3 out of 10 of the decisions where it used them.

## Guessing what it can’t see

To play a game forward, you need to know what everybody holds. The bot doesn’t, and we didn’t want it to cheat.

So before each play-out it deals the hidden cards again. Each player gets the right number of cards, close to what anybody could work out by counting. The unseen development cards are shuffled and dealt the same way. Our tests swap the real hidden cards for others and check that the bot still makes the same move.

## Did it help?

We wrote down what would count as a success before we ran each test, and ran each one once. A first trial of 840 games went well, at 54.5%, so we repeated it on new boards with the opening the bot uses here.

Two of the new bot against two of the previous default won **53.4%** of 1,200 games, where 50% is even. We also compared the two against other bots, on the same boards:

| Against | Before | Now |
|-|-:|-:|
| Three of bot 1798 | 61.8% | **66.8%** |
| Three of bot 1905 | 63.0% | **67.2%** |
| Two of bot 642 | 94.1% | **95.5%** |

Even is 25% when a bot plays alone against three, and 50% when two play against two. Each number comes from 1,200 to 1,600 games.

- **Against the previous default,** the gain is real but small. The margin of error runs from 50.9% to 55.9%.
- **Alone against three older bots,** it won 5.1 and 4.2 points more. Both gains are clear, with margins of 2.3 to 7.8 and 1.4 to 7.0.
- **Against bot 642,** the specialist every new default has to face, we can’t be sure it helped. The margin runs from −0.2 to 3.0 points, so it may have made no difference.

## What it still can’t do

- **It doesn’t think about trading while it plays forward.** Nobody offers anybody a trade in the play-outs, because weighing those offers takes about 16 times as long.
- **It has never practised trading.** While building this we noticed that all of the planner’s training games had trading between players switched off. It does trade with you, but it learned to judge plans in a world without it. That may be our best chance of a stronger bot, and it’s what we’d like to try next.
- **It stops when time is short.** After 0.7 seconds it starts no more play-outs and goes with the ones it has. On a busy server it may think a little less deeply than it did in our tests.

Want to see if you can beat it? [Start a game](/lobby) and pick **Planner v4 · play-outs**.
