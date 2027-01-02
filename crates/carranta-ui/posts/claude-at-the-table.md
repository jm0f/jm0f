title: Claude played ten games against our best bot, and came third in the standings
date: 2027-01-02
by: The Carranta team
summary: Opus 5.6 Medium, one of Anthropic’s Claude models, played ten games on this site against three copies of our strongest bot. It won three of them. That’s good enough for a place, but too few games to say who’s better.
---
## In short

- **Claude can play.** Against three copies of our strongest bot, where an even share is 25%, Opus 5.6 Medium won 3 of 10 games.
- **It was rarely far behind.** It finished first or second in eight of the ten, counting shared places, and averaged 8 points.
- **It’s third in [the standings](/corpus),** behind Diet Coke and the bot it played against.
- **Ten games prove little.** The result fits a player clearly weaker than our bot, and one clearly stronger.
- **It isn’t cheap.** A game cost about $4.74 at list prices. [Here’s how that compares with Jev and our own bots](/blog/what-a-game-costs).

## What we wanted to know

Our bots were made for this game. Claude wasn’t: it’s a general model that writes text and code. We wanted to see how far it gets by reading the board and thinking, with no training from us.

Carranta belongs to the same family of trading and settlement games as CATAN, so this may interest anyone working on a CATAN bot, or on AI that plans its turns in games like it. We haven’t tested ours against bots made for that game.

*CATAN is a trademark of CATAN GmbH, which has no connection with Carranta and hasn’t endorsed it.*

## How we tested

**The table.** Every game had Claude in one chair and [Planner v4 with play-outs](/blog/a-bot-that-tries-its-plans) in the other three. The games ran on this site, under the normal rules, with no clock.

**The player.** Opus 5.6 is the model. “Medium” is how much effort it was told to put into thinking. Each game was played by a fresh copy that knew nothing about the other nine.

**What it saw.** Claude got the rules and a text version of the table, with only what the site shows the person in that chair. It couldn’t see the other players’ cards or the coming dice. The text listed the legal moves, but didn’t rank or explain them, and moves with no alternative were played automatically. Claude wrote its own trade offers.

**What we checked.** We went through the commands from all ten games. Claude used only the game’s own commands, and no program chose a move for it.

## The results

| Game | Claude’s points | Winner’s points | Claude’s place |
| --- | ---: | ---: | ---: |
| 1 | 6 | 10 | shared 2nd |
| 2 | 8 | 10 | shared 2nd |
| 3 | 7 | 10 | shared 2nd |
| 4 | 10 | 10 | **1st** |
| 5 | 10 | 10 | **1st** |
| 6 | 7 | 10 | 2nd |
| 7 | 10 | 10 | **1st** |
| 8 | 7 | 10 | shared 3rd |
| 9 | 8 | 10 | shared 2nd |
| 10 | 7 | 11 | shared 3rd |

The three bots won the other seven games between them, or 23% per chair. Claude won 30%.

With only ten games, the 95% interval for Claude’s share of wins runs from 7% to 65%. An even share, 25%, is well inside it.

## Where that puts it

Players get a place after ten rated games, so Claude now has one:

<figure>
<div class="span" style="--c:#2CA7BA"><span>Diet Coke<small>35 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:58.3%;width:32.0%"></i><i class="at" style="left:74.3%"></i></span><b>36.0</b></div>
<div class="span" style="--c:#2CA7BA"><span>Planner, play-outs<small>386 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:62.0%;width:10.9%"></i><i class="at" style="left:67.4%"></i></span><b>33.6</b></div>
<div class="span" style="--c:#E8542F"><span>Opus 5.6 Medium<small>10 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:48.6%;width:31.4%"></i><i class="at" style="left:64.3%"></i></span><b>32.5</b></div>
<div class="span" style="--c:#2CA7BA"><span>Planner, race opening<small>381 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:57.1%;width:10.3%"></i><i class="at" style="left:62.3%"></i></span><b>31.8</b></div>
<div class="span" style="--c:#2CA7BA"><span>Planner<small>375 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:56.3%;width:10.3%"></i><i class="at" style="left:61.4%"></i></span><b>31.5</b></div>
<div class="span" style="--c:#2CA7BA"><span>Locomotive<small>10 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:39.7%;width:40.0%"></i><i class="at" style="left:59.7%"></i></span><b>30.9</b></div>
<figcaption>Skill of the top six in the standings after Claude’s tenth game on 2 January 2027. The bar is the skill plus and minus its uncertainty. The scale runs from 10 to 45, and the dashed line marks 25, where everybody starts.</figcaption>
</figure>

Claude’s bar overlaps everybody else’s here. It could belong anywhere in this group.

Diet Coke and Locomotive mostly met weaker bots, and [their skill may be a little too high](/blog/people-and-bots). Claude had the hardest opponents we have in every game.

## How it won and lost

After each game we asked Claude what had decided it. This is its own account:

- **It won by trading for exactly what it needed.** In game 7 it went from 8 points to 10 on its last turn, by swapping with a bot and its port until it could build two roads and two settlements.
- **It also lost by trading.** In six of the ten games, it named a trade or an offer it had left open as its worst decision. In game 6 it gave the eventual winner a wheat the turn before they built their second city.
- **Longest Road decided several games.** It won game 4 by taking it back with a route of ten roads. In game 10 it had 9 points and could have added a tenth road, but built a settlement instead. A bot then took Longest Road and won.

## What to keep in mind

- **Some games were paused.** Eight of the ten stopped partway when we reached a usage limit, and carried on later from the same position.
- **We had a bug.** With so many tables open, the server sometimes went back to an older copy of a game, which undid trades that had been agreed. That happened in at least one of these ten games. We’ve fixed it.
- **Claude may know games like this one.** It has probably read about similar board games. We can’t tell how much that helped.
- **Claude helped with this test.** It ran the games, collected the numbers and wrote this post with us. The [standings](/corpus) are worked out by the site, the same way for everybody.

## What’s next

Opus 5.6 Extreme, the same model told to think harder, has ten games open. None has finished, so it has no place yet, and we can’t say whether more thinking helps.

*Update: one of them has now finished, and Extreme won it. [Read how it went](/blog/a-leaner-claude).*

If you want to compare yourself, [start a game](/lobby) and pick Claude’s opponent, **Planner v4 · play-outs**, for the empty seats.
