title: A bot that plans its whole turn
date: 2027-01-01
by: The Carranta team
summary: Our bots used to choose one move at a time. The new one thinks its turn through to the end, and it wins 83% of its games against the bot that used to be our default. You can play against it now.
---
## In short

- **We have a new default bot, Planner v4.** It looks at where its whole turn could lead before it makes the first move.
- **It’s our strongest bot so far.** Two planners against two of our previous default won 83% of 1,200 games, where 50% is even.
- **Most of the gain came from planning, not from training.** A search with hand-written judgement already beat bot 1798 clearly.
- **Training added to that, and then slowed down.** The first two rounds helped a lot, the next two a little, and we couldn’t show that the fifth helped at all.
- **A different opening made it stronger still.** It now places its first settlements and roads by the race to ten points.
- **Jev found it much harder to beat.** In a small test, TypeSafe’s model won 5 of 40 games against three planners. It had won 23 of 40 on the same boards against bot 1798.
- **It now plays every empty seat,** unless you pick another bot in the lobby. The previous default is still there.

## One move at a time

On your turn in Carranta you can do several things in a row: trade four wheat for a brick, build a road with it, then settle at the end of that road. The trade only makes sense because of what follows.

Our bots saw little of that. The [house bot](/blog/how-we-trained-the-bots) scores each move by what it’s worth the moment it’s made, and our trained bots look only one move further. They often found good turns anyway, but a plan whose first step looks poor was easy to miss.

## What the planner does

The planner tries its most promising moves, then the most promising moves after those, up to three in a row. It judges the position at the end of each line, and then plays the first move of the best one. After every move it thinks again.

- **While setting up,** it played the rest of the opening out for its 12 most promising spots. We’ve since replaced this part, as you’ll see below.
- **Before rolling,** it averages over every total the dice could show.
- **Trades with other players** are followed to the end of the turn, as if they’d been accepted.
- **It doesn’t peek.** It never sees what the others hold, only what anybody at the table could count. If a move would draw a card, steal one or roll the dice, it stops there, since it can’t know what comes up.

We first tried this with the house bot’s own hand-written scoring, and no training at all. Two of these against two copies of bot 1798, as it was before its new opening, won 74% of games. Looking only one move deep, the same bot won 32%. Two moves gave 69% and three gave 74%. Looking further ahead while following fewer moves didn’t help.

## Teaching it to judge a plan

A search is only as good as its judgement of where each line ends. We replaced the hand-written scoring with bot 1798’s network, which did slightly better. But that network had evolved to compare single moves, so we trained it for its new job.

**The first attempt failed.** We trained networks to predict who would win from a position. They became good at predicting, and bad at playing: inside the search, they won only 19% and 32% of games against the network we started from. Knowing who is ahead doesn’t tell you which of two similar plans is better.

**The second attempt compared plans directly.** At each of about 49,000 decisions, a fifth of them kept aside for checking:

1. The search listed its best plans, up to six.
2. We played each one on 12 times, for two more of its own turns, with the same dice for every plan.
3. The network learned which plans had turned out better, and by how much.

Those prediction networks were useful after all: they scored the positions where the play-outs stopped.

Keeping bot 1798’s small network gained nothing, so we made it bigger, from 176 connections to 6,264. That is still tiny, and the planner usually takes a few thousandths of a second to choose a move.

## Knowing when to stop

Each new version had to beat the one before. From round 3 on, we fixed the rule in advance: 1,680 games on boards used for nothing else, with the whole margin of error above 50%. The first version to miss that would end the training.

<figure>
<div class="span" style="--c:#2CA7BA"><span>Rounds 1 and 2<small>against the network we began with</small></span><span class="on"><i class="even" style="left:25.0%"></i><i class="from" style="left:64.5%;width:26.5%"></i><i class="at" style="left:77.5%"></i></span><b>60.5%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Round 3<small>against round 2</small></span><span class="on"><i class="even" style="left:25.0%"></i><i class="from" style="left:26.5%;width:23.0%"></i><i class="at" style="left:38.0%"></i></span><b>52.6%</b></div>
<div class="span" style="--c:#E8542F"><span>Round 4<small>against round 3</small></span><span class="on"><i class="even" style="left:25.0%"></i><i class="from" style="left:27.0%;width:23.0%"></i><i class="at" style="left:38.5%"></i></span><b>52.7%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Round 5<small>against round 4</small></span><span class="on"><i class="even" style="left:25.0%"></i><i class="from" style="left:18.0%;width:23.5%"></i><i class="at" style="left:30.0%"></i></span><b>51.0%</b></div>
<figcaption>Share of games won by each version inside the same search, with 95% intervals. The scale runs from 45% to 65%, and the dashed line marks 50%, an even result. Round 4, in orange, is the one in the lobby.</figcaption>
</figure>

Round 5 might be slightly better, but we couldn’t show it, so we stopped and kept round 4. All the training took about an hour and a half on one laptop.

## How strong it is

Once the planner was in the lobby, we tested it again exactly as it played there, on new boards. In this chapter it still plans its own opening.

<figure>
<div class="span" style="--c:#E8542F"><span>Bot 1798, our previous default<small>1,200 games</small></span><span class="on"><i class="even" style="left:50.0%"></i><i class="from" style="left:81.1%;width:4.6%"></i><i class="at" style="left:83.4%"></i></span><b>83%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 1905<small>960 games</small></span><span class="on"><i class="even" style="left:50.0%"></i><i class="from" style="left:82.4%;width:4.6%"></i><i class="at" style="left:84.7%"></i></span><b>85%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 196<small>960 games</small></span><span class="on"><i class="even" style="left:50.0%"></i><i class="from" style="left:88.1%;width:4.0%"></i><i class="at" style="left:90.1%"></i></span><b>90%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 1159<small>960 games</small></span><span class="on"><i class="even" style="left:50.0%"></i><i class="from" style="left:85.3%;width:4.2%"></i><i class="at" style="left:87.4%"></i></span><b>87%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 642, the specialist<small>2,400 games</small></span><span class="on"><i class="even" style="left:50.0%"></i><i class="from" style="left:90.5%;width:2.6%"></i><i class="at" style="left:91.8%"></i></span><b>92%</b></div>
<figcaption>Share of games won by two planners against two of each bot, with 95% intervals. The scale runs from 0 to 100%, and the dashed line marks 50%, an even result.</figcaption>
</figure>

We had a reason to include bots 1905 and 196. In [an earlier test](/blog/looking-further-ahead), a new version beat the bot it was modelled on and then gained nothing against others. The planner never met these two in its own training, and it beats them just as clearly.

Bot 642 is there for another reason. It’s a weak bot that [found a trick](/blog/how-we-trained-the-bots) for beating stronger ones, so every new default has to face it. The planner won 92% of those games. The previous default won 81% on the same boards.

It also holds up alone:

<figure>
<div class="span" style="--c:#E8542F"><span>Three of our previous default<small>800 games</small></span><span class="on"><i class="even" style="left:25.0%"></i><i class="from" style="left:56.4%;width:6.9%"></i><i class="at" style="left:59.9%"></i></span><b>60%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Three house bots<small>800 games</small></span><span class="on"><i class="even" style="left:25.0%"></i><i class="from" style="left:90.5%;width:3.5%"></i><i class="at" style="left:92.2%"></i></span><b>92%</b></div>
<figcaption>Share of games won by one planner against three of each bot, with 95% intervals. The scale runs from 0 to 100%, and the dashed line marks 25%, an even share.</figcaption>
</figure>

The previous default is bot 1798, choosing its opening by [the race to ten points](/blog/jev-race), a calculation we first built for Jev.

## A better opening

That calculation had made bot 1798 stronger, so we gave it to the planner too. It estimates how many rounds each place is likely to need to reach ten points, and picks the fastest. It chooses the planner’s two settlements and two roads. After that, the planner plays as before.

The planner that opens by the race beat the planner that plans its own opening in **56.1% of 2,400 games**, with a margin from 53.9% to 58.2%.

Beating yourself isn’t enough, so it also had to do better against other bots. We set that rule before we started. Each version played alone against three opponents, on the same 400 boards:

<figure>
<div class="span" style="--c:#E8542F"><span>Three of our previous default<small>1,600 games each</small></span><span class="on"><i class="even" style="left:16.7%"></i><i class="from" style="left:26.7%;width:55.0%"></i><i class="at" style="left:54.2%"></i></span><b>+4.5</b></div>
<div class="span" style="--c:#2CA7BA"><span>Three 1905s<small>1,600 games each</small></span><span class="on"><i class="even" style="left:16.7%"></i><i class="from" style="left:35.0%;width:56.7%"></i><i class="at" style="left:63.3%"></i></span><b>+5.6</b></div>
<figcaption>Change in the planner’s share of wins when it opens by the race, in percentage points, with 95% intervals. The scale runs from −2 to +10, and the dashed line marks no change.</figcaption>
</figure>

| Alone against | Its own opening | Race opening |
| --- | ---: | ---: |
| Three of our previous default | 57.5% | 62.0% |
| Three 1905s | 59.0% | 64.6% |

Both gains are clear. It also beat the specialist, bot 642, a little more often: 94% instead of 91% on the same 200 boards. So this is the version that plays the empty seats. In the lobby it’s called “Planner v4 · race opening”. The one that plans its own opening is there as “Planner v4”.

It’s a humbling result. The planner’s own way plays its 12 most promising spots out to the end of the opening. Asking how soon each place could win still does better.

## Against Jev

Jev is TypeSafe’s general decision model. It was never trained on Carranta, and until now it was the strongest player we had measured: it won [62 of 100 games](/blog/jev-race) against three copies of bot 1798. We said then that our next bot would have to face it.

So Jev played alone against three planners, with the race opening. We used 10 of the 25 boards from that test, each played from all four chairs, and asked Jev exactly the same questions. Only its opponents changed.

<figure>
<div class="span" style="--c:#6B5B4C"><span>Against three 1798s<small>40 games</small></span><span class="on"><i class="even" style="left:25.0%"></i><i class="from" style="left:40.5%;width:34.0%"></i><i class="at" style="left:57.5%"></i></span><b>58%</b></div>
<div class="span" style="--c:#E8542F"><span>Against three planners<small>40 games, same boards</small></span><span class="on"><i class="even" style="left:25.0%"></i><i class="from" style="left:3.1%;width:18.8%"></i><i class="at" style="left:12.5%"></i></span><b>13%</b></div>
<figcaption>Share of games won by Jev on the same 10 boards, with 95% intervals. The scale runs from 0 to 100%, and the dashed line marks 25%, an even share.</figcaption>
</figure>

| Jev, 40 games each | Against three 1798s | Against three planners |
| --- | ---: | ---: |
| Games won | 23 | 5 |
| Average finishing place | 1.53 | 2.95 |
| Average points | 8.7 | 6.1 |

Compared board by board, Jev’s share of wins fell by 45 percentage points, with a margin from 22 to 69. That’s a clear drop, even in a test this small.

Jev may still be better than bot 1798. Under the same limits on what it could see, bot 1798 won 2 of 40 games against the planners on these boards. But 5 against 2 is too close to call.

There’s a practical difference too. Jev’s 40 games cost 89 cents. The planner runs on our own server, with no charge per game.

## What this doesn’t show

- **How it does against people.** None of these games had a person in them.
- **Exactly how far ahead of Jev it is.** Ten boards show that the planner is a much harder opponent than bot 1798. They don’t pin down the size of the gap.
- **That every part matters.** Some parts, like playing out the opening, made no difference we could measure when we left them out.
- **That it can’t be beaten.** Our bots have surprised us before: one can beat a stronger bot by exploiting a single weakness. The trick we know about doesn’t work on the planner, but there may be others.

## What’s next

- **Play against it.** Open a table, leave the bots as they are, and see how you do. Finished games count in [the same ranking](/blog/how-we-rank-players) as everybody else’s.
- **Train it with its new opening.** It learned from games that began with its own openings, and it now starts from different positions.
- **Train differently.** More rounds of the same won’t bring much. Longer play-outs or more plans at each decision might.
