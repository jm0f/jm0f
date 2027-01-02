title: Building a stronger yardstick: Jev now races for 10 points
date: 2026-12-31
by: The Carranta team
summary: Our neural networks need a strong opponent to be measured against. Telling Jev how soon each opening is likely to reach 10 points made its openings much better. It also raises a question: whose skill are we measuring?
---
## In short

- **The goal is a better yardstick.** We’re tuning what we ask Jev to get the strongest automated baseline we can, so that we can measure our own neural networks against it.
- **One change helped far more than any other.** We now tell Jev how many rounds each opening is likely to need to reach 10 points. Its openings went from winning 24.9% of games to 31.0%, where 25% is par.
- **In full games, Jev won 62 of 100** against three copies of our strongest network. In our first test it won 47 on the same boards. Part of that rise could be chance.
- **Much of the opening skill is ours, not Jev’s.** A program that simply takes our top-ranked option wins 30.0%, with no model at all.
- **So a result belongs to the whole system:** the model, the question and the facts we compute for it. That also applies to our earlier comparison of Jev and Luna.

## Why we’re tuning an opponent

We train small neural networks to play Carranta, and they [learn by playing against other bots](/blog/how-we-trained-the-bots). That has a blind spot: a network can get better at beating its relatives without getting better at the game. We’ve [seen that happen](/blog/looking-further-ahead).

A good yardstick comes from outside that family. Jev is a general decision model that was never trained on Carranta. We describe the position and the options in words and numbers, and it picks one. In [our first test](/blog/jev-and-luna) it won 47% of 100 games against three copies of bot 1798, our strongest network.

A weak yardstick is easy to beat and proves little. So before we measure our networks against Jev, we want Jev to play as well as we can get it to.

Carranta belongs to the same family of trading and settlement games as CATAN, so this may interest anyone working on a CATAN bot, or on AI that plans its turns in games like it. We haven’t tested ours against bots made for that game.

*CATAN is a trademark of CATAN GmbH, which has no connection with Carranta and hasn’t endorsed it.*

## What decides a good opening?

We test the opening by itself. Jev chooses two settlements and two roads for one chair, and bot 1798 chooses for the other three. Bot 1798 then plays all four chairs to the end, 20 times per opening. If Jev’s openings are as good as the bot’s, they win 25%.

Our [last change](/blog/jev-roads) brought Jev up to par. It still picked the most productive place 96% of the time, so we asked whether production is the right thing to chase.

We looked back at 4,233 openings from our earlier tests and compared what they had in common with how often they won. Production said fairly little, and ports even less. The best single clue was an estimate of **how many rounds a player needs to reach 10 points**, compared with the opponents. The fastest fifth of openings won 36% of their games, and the slowest fifth 14%.

## Estimating the race

For every place Jev could choose, our software now does three things:

1. **It plays out the rest of the opening,** with our simple house bot placing for everyone. For Jev’s own second settlement, it looks for the place with the best race.
2. **It finds the fastest plan to 10 points** for each player. It tries the possible orders of settlements, cities and development cards, and counts how long each step takes to pay for, including trades with the bank and ports.
3. **It ranks the options** by how far Jev would be ahead of the average opponent.

It’s a rough estimate. It ignores the robber, trades between players, and other players getting in the way.

Because openings that win can have other things in common, we first tested the estimate without any model. A simple program that opened by the estimate alone won 28.2% on 250 boards we hadn’t used before. That was reason enough to build it for Jev.

## The result

<figure>
<div class="span" style="--c:#6B5B4C"><span>Original question<small>Jev</small></span><span class="on"><i class="even" style="left:35.7%"></i><i class="from" style="left:17.1%;width:15.0%"></i><i class="at" style="left:24.3%"></i></span><b>23.4%</b></div>
<div class="span" style="--c:#6B5B4C"><span>Roads question<small>Jev</small></span><span class="on"><i class="even" style="left:35.7%"></i><i class="from" style="left:27.1%;width:15.7%"></i><i class="at" style="left:35.0%"></i></span><b>24.9%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Race ranking alone<small>no model</small></span><span class="on"><i class="even" style="left:35.7%"></i><i class="from" style="left:63.6%;width:15.0%"></i><i class="at" style="left:71.4%"></i></span><b>30.0%</b></div>
<div class="span" style="--c:#E8542F"><span>Race question<small>Jev</small></span><span class="on"><i class="even" style="left:35.7%"></i><i class="from" style="left:70.7%;width:15.0%"></i><i class="at" style="left:78.6%"></i></span><b>31.0%</b></div>
<figcaption>Share of games won by openings on the same 250 boards, with 95% intervals. The scale runs from 20% to 34%, and the dashed line marks 25%, which is par.</figcaption>
</figure>

Compared board by board, the race question gained **6.1 points** over the roads question, with a margin from 4.8 to 7.3. The roads question itself had gained 1.5.

Jev also plays differently. It now picks the most productive place 36% of the time instead of 96%. Its openings produce less, and win more.

### Against other bots

All of these games were played by bot 1798, so the gain could have been specific to that bot. To check, we let two of our other networks place the opposing pieces and play the games out, on 250 new boards. To avoid paying for the model again, we used the program that takes our top-ranked option:

| Opponent | Games won | Margin of error |
| --- | ---: | ---: |
| Bot 1798 | 30.0% | 28.9–31.0% |
| Bot 196 | 30.1% | 28.9–31.3% |
| Bot 1905 | 29.3% | 28.2–30.4% |

The first row is the result from above. The gain holds against all three bots. These numbers are for our ranking, not for Jev itself.

## Full games

An opening is only the start, so we also let Jev play whole games with its new questions, against three copies of bot 1798. We used the same 25 boards as in our first test, each played from all four chairs. Here an even share is 25%.

<figure>
<div class="span" style="--c:#6B5B4C"><span>First question<small>100 games</small></span><span class="on"><i class="even" style="left:8.3%"></i><i class="from" style="left:26.8%;width:36.3%"></i><i class="at" style="left:45.0%"></i></span><b>47%</b></div>
<div class="span" style="--c:#E8542F"><span>New questions<small>100 games</small></span><span class="on"><i class="even" style="left:8.3%"></i><i class="from" style="left:53.5%;width:33.0%"></i><i class="at" style="left:70.0%"></i></span><b>62%</b></div>
<figcaption>Share of full games won against three copies of bot 1798 on the same 25 boards, with 95% intervals. The scale runs from 20% to 80%, and the dashed line marks 25%, an even share.</figcaption>
</figure>

| 100 games each | First question | New questions |
| --- | ---: | ---: |
| Games won | 47% | 62% |
| Margin of error | 36–58% | 52–72% |
| Average finishing place | 1.77 | 1.47 |
| Average points | 8.48 | 8.90 |

Jev clearly beats bot 1798, by a wide margin. Whether it got stronger is less certain. Compared board by board, it won 15 points more, but the margin runs from −2 to +32, so it just includes no change. Its finishing place improved by 0.30, with a margin from 0.01 to 0.59, which only just excludes it.

The true gain is probably smaller than 15 points. Our opening tests used far more games, and there the roads and race questions together added about 7 to 8 points.

## The exact question

Jev used to be asked this about its settlements:

> Where should `you` place this free settlement? High production, a variety of resources and room to expand all matter.

Now it’s asked this:

> Where should `you` place this free settlement, to reach 10 points before the opponents do? `race_to_10_points` estimates how many rounds that takes and by which plan, and matters most. Among places with a similar race, prefer producing all five resources, plenty of wood, several open places to expand to, and an income that does not hang on a single tile. The estimates come from playing the rest of the setup out with every player placing sensibly.

The question about roads changed in the same way. Each option comes with the estimate behind it. Here is the most important part for one place out of 54, on a real board:

```json
{
  "race_to_10_points": {
    "compared": "the best of 54",
    "your_likely_rounds": 15.2,
    "opponents_likely_rounds": 18.0,
    "your_fastest_plan": "2 cities, then a settlement 1 road away, then a city, then a settlement 1 road away, then a city, then development cards worth about 1"
  }
}
```

This place pays out on 9 of the 36 possible dice rolls. The most productive place on the board paid out on 13, but its race ranked only 8th, at 17.1 rounds. Jev chose the faster one.

Jev also learns where its second settlement is likely to go, what it would then produce, which resources it would lack, and how much of its income hangs on a single tile. We no longer rank the places by production.

## Whose skill is it?

Look again at the two highest results. Our ranking alone wins 30.0%, and Jev with that ranking wins 31.0%. Jev took our top choice for its settlements 75% of the time. Where it didn’t, it seems to have used its freedom well, but its edge of 1.0 point only just excludes zero: the margin runs from 0.1 to 1.9.

So did Jev learn to open well, or did we tell it the answer?

**Mostly, we told it.** Jev is the same model as before. We looked at thousands of openings, worked out what matters, wrote code to calculate it, and put the result into the question. The model weighs those facts and sometimes overrules them, but much of the thinking happens before it’s asked.

Yet there’s no neutral way to ask, either. Our first question ranked places by production, and that quietly told Jev what to value. It did as it was told and picked the most productive place nearly every time. What looked like Jev’s judgement was partly ours, and it was worse advice.

### What this means for Jev and Luna

We [compared Jev with OpenAI’s Luna](/blog/jev-and-luna) by giving both the same wording and the same facts. That was fair in one sense, but it answered a narrow question: which model does better *with this prompt*? One model may need the facts spelled out where the other works them out for itself. A different prompt could change the gap, or even the order.

It works the other way too. We’ve now tuned the opening for Jev alone. Putting today’s Jev against the Luna of our first test would mostly measure our extra work. A fair rematch would give both the new question, or give both the same effort in tuning. Those are two different experiments.

### Why it’s still a good yardstick

If we wanted to know how clever Jev is, all this help would be a problem. A yardstick has a different job: it should be strong, stay the same, and come from outside the family of networks we’re testing. For that, it doesn’t matter whether the skill sits in the model or in the question, as long as we say so.

We therefore treat the model and its question as one player with a version number. This one is `jev-1.16.0`, question version 3. Whenever a word or a fact changes, the number goes up, and results are never mixed.

It also makes the test more interesting. Our networks have to discover for themselves what we’ve written down for Jev. A network that beats this baseline has beaten a general model *plus* what we know about the opening.

## What this doesn’t show

- **100 full games are few.** They show that Jev is strong, but not exactly how much the new questions added.
- **The boards weren’t completely fresh.** Some of the openings that gave us the idea were played on the same 250 boards as the main result. The tests without a model, on new boards, point the same way.
- **The estimate has our bots’ habits built in.** It expects everyone to place like our house bot. People may not.
- **Jev itself has only faced bot 1798.** For the other bots, we tested our ranking.

## What comes next

- **Measure our networks against it.** The next one will face this Jev on the same 25 boards. The fewer games Jev wins, the stronger the network, and 62% is the number to bring down.
- **Try the same idea after the opening.** How soon each move leads to 10 points could be useful all game long.
- **Offer Luna the same question,** to learn how much of the difference between models survives a better prompt.

The new question is live. When you play against Jev in Carranta, it now opens this way.
