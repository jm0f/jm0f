title: Jev opens better when its roads look ahead
date: 2026-12-31
by: The Carranta team
summary: We tried three new ways of asking Jev for its opening moves. Only one helped: telling it what each road is likely to reach once everybody has placed.
---
## In short

- **The question:** thinking further ahead in the opening [didn’t make our own bot stronger](/blog/looking-further-ahead). Could it still help Jev, a very different kind of player?
- **For its roads, yes.** We now tell Jev which places each road will probably still reach once everybody has placed. On 250 new boards, its openings went from winning 23.4% of games to 24.9%, where 25% is par.
- **Two other ideas did nothing.** Adding look-ahead to every opening question didn’t help, and neither did asking for a better balance between production and variety.
- **It’s a small gain, and it’s live.** It amounts to one or two extra wins per 100 games in our test.

*Update: Jev’s opening questions have since changed again, for a much larger gain. [Read what we changed](/blog/jev-race).*

## Why we looked at Jev’s openings

Jev is a general decision model that was never trained on Carranta. For every move, we describe the position and the options in words and numbers, and Jev picks one. In [our first test](/blog/jev-and-luna) it won 47% of 100 games against three copies of our strongest bot, bot 1798.

The opening is the one part of the game without dice or hidden cards. Each player places two settlements and two roads, and the choices are hard to undo. We wanted to know how good Jev is at that part alone.

Carranta belongs to the same family of trading and settlement games as CATAN, so this may interest anyone working on a CATAN bot, or on AI that plans its turns in games like it. We haven’t tested ours against bots made for that game.

*CATAN is a trademark of CATAN GmbH, which has no connection with Carranta and hasn’t endorsed it.*

## Measuring only the opening

Full games are noisy, because dice and cards can hide a small difference. So we let Jev choose an opening for one chair and bot 1798 choose the other three. Then bot 1798 played all four chairs to the end, 20 times per opening.

Only the opening differs, so **25% is par**: Jev’s openings are then as good as bot 1798’s.

On the first 100 boards, Jev’s openings won 22.8%, with a margin of error from 21.1% to 24.5%. That’s slightly below par, so there was a little room to improve.

## Three new ways to ask

We didn’t change Jev itself, only what we ask it.

- **Look-ahead** adds a forecast to every opening question. For a settlement, it names the likely second settlement and what would still be open nearby.
- **Balance** drops the ranking by production, and asks Jev to weigh variety, ports and room to expand just as much. Jev had been picking the most productive spot 94% of the time, which looked like a weakness.
- **Roads** leaves the settlement question alone. Only the question about the two free roads changes.

<figure>
<div class="span" style="--c:#2CA7BA"><span>Look-ahead<small>first 100 boards</small></span><span class="on"><i class="even" style="left:50.0%"></i><i class="from" style="left:18.5%;width:51.3%"></i><i class="at" style="left:44.2%"></i></span><b>−0.4</b></div>
<div class="span" style="--c:#2CA7BA"><span>Balance<small>first 100 boards</small></span><span class="on"><i class="even" style="left:50.0%"></i><i class="from" style="left:17.8%;width:64.7%"></i><i class="at" style="left:50.2%"></i></span><b>0.0</b></div>
<div class="span" style="--c:#E8542F"><span>Roads<small>first 100 boards</small></span><span class="on"><i class="even" style="left:50.0%"></i><i class="from" style="left:49.0%;width:38.7%"></i><i class="at" style="left:68.3%"></i></span><b>+1.1</b></div>
<div class="span" style="--c:#E8542F"><span>Roads<small>250 new boards</small></span><span class="on"><i class="even" style="left:50.0%"></i><i class="from" style="left:60.3%;width:27.7%"></i><i class="at" style="left:74.2%"></i></span><b>+1.5</b></div>
<figcaption>Change in the share of games won compared with the original question on the same boards, in percentage points, with 95% intervals. The scale runs from −3 to +3, and the dashed line marks no change.</figcaption>
</figure>

Look-ahead and balance both changed what Jev did, but not how often it won. With balance, Jev picked the most productive spot only 38% of the time, and its openings were no better for it.

Roads looked promising, but its margin just included no change. It was also our third attempt on the same boards, and the best of several tries can simply be lucky. So we set a rule: Jev would only get the new question if it clearly won more on boards we hadn’t used yet.

## The confirmation

| 250 new boards, 20,000 games each | Original question | Roads question |
| --- | ---: | ---: |
| Games won | 23.4% | 24.9% |
| Margin of error | 22.4–24.5% | 23.8–26.0% |

Compared board by board, the gain was 1.5 points, with a margin from 0.6 to 2.3. That passed our rule. Jev’s openings are now about as good as bot 1798’s, though not better.

## What the roads question does

Each free road is placed right after a settlement, while other players may still have settlements to place. The original question named the best open spot in each direction *at that moment*. But a good spot is attractive to everyone.

In the confirmation games, **the spot we named would probably be gone after the opening in 41% of directions**. We were pointing Jev’s roads at places that were about to disappear.

Now we first play out the rest of the opening, with our simple house bot placing for everyone. Then we tell Jev what is left within one or two more roads: the production, any port, and how many roads it takes. We also ask it to point the road where the most production, or a useful port, will be easy to reach once the opening is over.

Here is one real choice. The numbers are how many of the 36 possible dice rolls pay out:

| Direction | Best spot now | Best spot likely left |
| --- | --- | --- |
| A | 12 | 7, with a port, one more road |
| B | 9 | 7, two more roads |
| C | 8 | 5, one more road |

All three of the spots we used to name would probably be gone.

## The exact questions

This is what Jev was asked before, word for word:

> Which way should the free road of `you` point, for the best next settlement?

For direction A in the example above, it came with these facts:

```json
{
  "one_more_road_would_reach": {
    "tiles": [
      "brick on 8 (5 rolls per 36)",
      "ore on 10 (3 rolls per 36)",
      "brick on 5 (4 rolls per 36)"
    ],
    "total_rolls_per_36": 12,
    "resources_you_do_not_produce_yet": ["ore"]
  },
  "your_longest_road": "0 before, 1 after"
}
```

And this is what we ask now:

> Which way should the free road of `you` point? Point it where the most production, or a useful port, will be easily available to `you` once the setup is completed. `likely_within_reach_after_setup` lists the places this road leads to that should still be open then, from playing the rest of the setup out with every player placing sensibly.

Jev still gets the facts above, plus a new list for each direction. For direction A it has three places:

```json
{
  "likely_within_reach_after_setup": [
    {
      "more_roads_needed": 1,
      "port": ["3 for 1 port, any resource"],
      "tiles": [
        "ore on 10 (3 rolls per 36)",
        "wheat on 9 (4 rolls per 36)"
      ],
      "total_rolls_per_36": 7,
      "resources_you_do_not_produce_yet": ["ore"]
    },
    {
      "more_roads_needed": 2,
      "port": ["3 for 1 port, any resource"],
      "tiles": ["wheat on 9 (4 rolls per 36)"],
      "total_rolls_per_36": 4,
      "resources_you_do_not_produce_yet": []
    },
    {
      "more_roads_needed": 2,
      "tiles": ["ore on 10 (3 rolls per 36)"],
      "total_rolls_per_36": 3,
      "resources_you_do_not_produce_yet": ["ore"]
    }
  ]
}
```

The settlement question is the same as it always was:

> Where should `you` place this free settlement? High production, a variety of resources and room to expand all matter.

The two versions that didn’t help changed it like this:

- **Look-ahead** kept that text and added: “Fields starting with `likely` come from playing the rest of the setup out, with every player placing sensibly.” The same sentence was added to the road question.
- **Balance** replaced it with: “Where should `you` place this free settlement? The place with the highest production is often not the best one. Weigh production equally with producing all five resources between `your` two settlements, a port that suits them, and good open places to expand to.”

With every question, Jev also gets a description of the whole position: every player’s production, ports and points, for example.

## Why it helped here and not before

Our own bot [gained nothing](/blog/looking-further-ahead) from thinking further ahead. But it already plays the opening out in its head, so more of the same added little. Jev only knows what we tell it, and we had left out something that mattered.

Even for Jev, more information wasn’t better by itself. The look-ahead version also said whether each road’s target would still be open, but not what else would be left, and it didn’t help. We think Jev needed the actual alternatives and a clear goal, but we haven’t tested those two separately.

## What this doesn’t show

- **Bot 1798 played the rest of the games.** With Jev playing on from its own openings, the gain could be smaller or larger. Showing a gain this small in full games would take many thousands of them.
- **Jev’s real strength lies elsewhere.** On the same 25 boards, Jev won 47% when it played whole games, but its openings won only 22% when bot 1798 played on. What it does after the opening matters far more.
- **We tested against one bot.** We don’t know how the new roads do against people, who may place differently from what we forecast.

## Recommendations for future research

- **Separate the two changes.** Test the new facts and the new wording on their own, to learn which one helps.
- **Look for other stale facts.** Any question that describes the board as it is now, when it’s about to change, could mislead Jev in the same way.
- **Study Jev’s middle game.** That’s where it beats our bot, and we don’t yet know how.
