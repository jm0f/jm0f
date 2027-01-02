title: A bot that remembers your cards
date: 2027-01-02
by: The Carranta team
summary: Our newest bot keeps track of the cards it has seen change hands, so it has a much better idea of what you’re holding. It beat our previous best bot in a 4,800-game trial, then went straight to the top of the standings after 250 games.
---
## In short

- **Our newest bot remembers cards.** It follows every card it sees move, and works out what everybody could still be holding.
- **Its guesses are much better.** At the start of a turn it knows an opponent’s exact hand 89% of the time. The simpler count our bots used before gets 61%.
- **That makes it a little stronger.** It won 52.3% of 4,800 games against the same bot without the memory, where 50% is even.
- **It’s first in [the standings](/corpus).** It won 127 of its first 250 games there, or 51%, where an even share is 25%.
- **It doesn’t peek.** It only uses what anybody at the table could see and remember.

It’s our new default bot, so it plays every empty seat unless you pick another. In the lobby it’s called **Planner v4 · card memory**.

## What the old bot forgot

Almost every card in Carranta moves in the open. Everybody sees what a roll pays, what a road costs and what changes hands in a trade. So if you pay attention, you can know most of what the others hold.

The exception is a steal. When one player steals from another, only those two see the card.

Our bots already kept a count, but a rough one. After a steal it held an average, such as “two thirds of a wood and a third of an ore”. Nobody holds a third of an ore. To picture a hand, the bot rounded that average to whole cards, and it could easily round to the wrong ones.

The bot also knew nothing about development cards except how many you had.

Carranta belongs to the same family of trading and settlement games as CATAN, so this may interest anyone working on a CATAN bot, or on AI that plans its turns in games like it. We haven’t tested ours against bots made for that game.

*CATAN is a trademark of CATAN GmbH, which has no connection with Carranta and hasn’t endorsed it.*

## How it remembers hands

Instead of an average, the new bot keeps a list of every set of hands that’s still possible, and how likely each one is.

Say Ada holds two wood and an ore, and Ben holds nothing. Ben steals a card from Ada, and the bot is watching:

| What happens | Ben’s hand | Ada’s hand |
| --- | --- | --- |
| Ben steals a card from Ada | wood (67%) or ore (33%) | wood and ore, or two wood |
| Ben offers an ore in a trade | ore, for certain | two wood, for certain |

Ben’s offer shows that the stolen card was the ore, so the bot now knows both hands.

Every steal it can’t see makes the list longer. Everything else can make it shorter: a price paid, a card offered, or a monopoly that takes all of one resource.

## How it guesses development cards

Development cards stay hidden until they’re played, but waiting gives them away.

Most cards get played soon after they’re bought. A victory point card never is. So the longer a card sits in your hand, the more likely it is to be a victory point. The bot remembers how many turns you’ve held each card without playing it, and which cards have already been played.

We set those odds by watching how our own planner plays its cards. Somebody who likes to hold cards back could fool it.

## What it does with this

The new bot is [the one that tries its plans before choosing](/blog/a-bot-that-tries-its-plans), with the memory added. It uses what it remembers in two places:

- **When it judges a position,** it has a sharper count of what the others hold.
- **When it plays a plan forward,** it has to deal out the hidden cards first. Now it deals hands that fit everything it has seen.

The neural network is the same as before. We didn’t train it again.

## Did it help?

We wrote down what would count as a success first, then ran each match once.

| Match | With memory | Without | Difference |
| --- | ---: | ---: | ---: |
| Against the same bot without memory | **52.3%** | 47.7% | |
| Alone against three of Racer 1798 | 68.9% | 66.6% | +2.2 |
| Alone against three of Trained 1905 | 69.6% | 69.8% | −0.2 |
| Two against two of bot 642 | 95.8% | 95.5% | +0.3 |

The first match is 4,800 games, two against two. The next two are 1,600 games each way, and the last is 1,200.

- **Against the bot without memory,** the gain is small but real. The margin of error runs from 51.1% to 53.5%.
- **Alone against three older bots,** we can’t be sure it helped. On average it did 1 point better, but the margin runs from −0.9 to 2.9.
- **Against bot 642,** the specialist [every new default has to face](/blog/how-we-trained-the-bots), the memory made no clear difference. The margin runs from −1.1 to 1.7 points. This was the last check before we made it the default.

## 250 games on the live server

Then we had the server play 250 games to give it a place in the standings. The new bot sat at every table, against three different bots from our best eight.

| Bot | Games | Wins | Win rate |
| --- | ---: | ---: | ---: |
| **Planner v4, card memory** | **250** | **127** | **50.8%** |
| Planner v4, play-outs | 94 | 32 | 34.0% |
| Planner v4 | 93 | 30 | 32.3% |
| Planner v4, race opening | 95 | 27 | 28.4% |
| Racer 1798 | 94 | 12 | 12.8% |
| Trained 1905 | 93 | 8 | 8.6% |
| Trained 1798 | 94 | 8 | 8.5% |
| Trained 1159 | 94 | 4 | 4.3% |
| Trained 196 | 93 | 2 | 2.2% |

The others’ win rates are low partly because every one of their games had the new bot in it. Don’t compare them with [our earlier 750 games](/blog/people-and-bots), where the field was different.

How hard its games were depended on how many of the other planners sat down:

| Other planners at the table | Games | Won by the new bot |
| --- | ---: | ---: |
| None | 45 | 27 (60%) |
| One | 132 | 74 (56%) |
| Two | 69 | 25 (36%) |
| Three | 4 | 1 |

It met the version without memory 94 times. The new bot won 41 of those games, the old one 32, and somebody else the other 21.

## Where that puts it

<figure>
<div class="span" style="--c:#E8542F"><span>Planner, card memory<small>250 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:70.3%;width:11.4%"></i><i class="at" style="left:76.0%"></i></span><b>36.6</b></div>
<div class="span" style="--c:#6B5B4C"><span>Diet Coke<small>35 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:58.3%;width:32.0%"></i><i class="at" style="left:74.3%"></i></span><b>36.0</b></div>
<div class="span" style="--c:#6B5B4C"><span>Opus 5.6 Medium<small>10 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:48.6%;width:31.4%"></i><i class="at" style="left:64.3%"></i></span><b>32.5</b></div>
<div class="span" style="--c:#2CA7BA"><span>Planner, race opening<small>476 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:58.9%;width:10.3%"></i><i class="at" style="left:64.0%"></i></span><b>32.4</b></div>
<div class="span" style="--c:#2CA7BA"><span>Planner, play-outs<small>481 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:56.9%;width:10.3%"></i><i class="at" style="left:62.0%"></i></span><b>31.7</b></div>
<div class="span" style="--c:#2CA7BA"><span>Planner<small>468 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:56.0%;width:10.3%"></i><i class="at" style="left:61.1%"></i></span><b>31.4</b></div>
<div class="span" style="--c:#6B5B4C"><span>Locomotive<small>10 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:39.7%;width:40.0%"></i><i class="at" style="left:59.7%"></i></span><b>30.9</b></div>
<div class="span" style="--c:#2CA7BA"><span>Racer 1798<small>469 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:28.6%;width:10.3%"></i><i class="at" style="left:33.7%"></i></span><b>21.8</b></div>
<div class="span" style="--c:#2CA7BA"><span>Trained 1798<small>477 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:24.3%;width:10.3%"></i><i class="at" style="left:29.4%"></i></span><b>20.3</b></div>
<div class="span" style="--c:#2CA7BA"><span>Trained 1905<small>469 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:23.4%;width:10.3%"></i><i class="at" style="left:28.6%"></i></span><b>20.0</b></div>
<div class="span" style="--c:#2CA7BA"><span>Trained 196<small>473 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:19.1%;width:10.3%"></i><i class="at" style="left:24.3%"></i></span><b>18.5</b></div>
<div class="span" style="--c:#2CA7BA"><span>Trained 1159<small>475 rated games</small></span><span class="on"><i class="even" style="left:42.9%"></i><i class="from" style="left:18.0%;width:10.3%"></i><i class="at" style="left:23.1%"></i></span><b>18.1</b></div>
<figcaption>Skill in the standings on 2 January 2027, after the 250 games. The bar is the skill plus and minus its uncertainty. The scale runs from 10 to 45, and the dashed line marks 25, where everybody starts. The newest bot is in orange, our other bots in blue, and people and Claude in brown.</figcaption>
</figure>

It’s first, just ahead of Diet Coke. But don’t read too much into that:

- **Diet Coke could still be better.** The gap is 0.6, and Diet Coke’s rating rests on 35 games. The two haven’t been compared enough to say.
- **250 games can’t measure a small gain.** The new bot is 4.9 points above the version without memory here, which looks like a lot. The 4,800-game trial says the real difference is small, and that’s the number to trust.
- **The other planners are close together.** The one that only opens by the race is now above the one that also tries its plans, although the second beat the first in our tests.

## What it still can’t do

- **It doesn’t know your habits.** It assumes everybody plays development cards the way our planner does.
- **It has hardly met any people.** All of these tests were against other bots. Against you, the memory could matter more, or less.
- **It still hasn’t practised trading.** That’s the next thing we’re testing.

Want to see how much it remembers? [Start a game](/lobby), and it’ll be waiting in the empty seats.
