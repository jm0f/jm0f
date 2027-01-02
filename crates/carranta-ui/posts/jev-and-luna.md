title: Two decision models at one board: close on strength, far apart on price
date: 2026-12-31
by: The Carranta team
summary: We let TypeSafe’s Jev and OpenAI’s GPT-6 Luna play Carranta. Both held their own against our strongest bot. Jev finished higher on average, and cost about half as much.
---
## In short

- **Both can play.** Against three copies of our best bot, where an even share is 25%, Jev won 47% of 100 games and Luna 40% of 68.
- **Jev has a slight edge.** On the 68 starting positions both played, Jev finished higher on average: 1.68 against 2.06, where 1 is first. The gap in wins could still be chance, and Luna won the small head-to-head 7–3.
- **Jev costs half as much.** A game costs about 2.5 cents with Jev and 4.9 cents with Luna.

## What we wanted to know

A new kind of model doesn’t write text. It reads a situation and a list of options, and returns a probability for each one. That suits a board game, where every move is a choice from a list. We asked two questions: can such a model play well without us training it for our game, and which of the two we tested is the better opponent for the money?

Carranta belongs to the same family of trading and settlement games as CATAN, so this may interest anyone working on a CATAN bot, or on AI that plans its turns in games like it. We haven’t tested ours against bots made for that game.

*CATAN is a trademark of CATAN GmbH, which has no connection with Carranta and hasn’t endorsed it.*

## The models

|  | Jev | Luna |
| --- | ---: | ---: |
| Provider | TypeSafe | OpenAI |
| Exact model ID | `jev-1.16.0` | `gpt-6-luna` |
| Interface | System One API | Decisions API |
| Version fixed? | Yes | No dated version offered |
| List price, per million input tokens | $0.042 | $0.10 |

Neither provider charged for output on these interfaces. Because Luna has no dated version, our results describe the model as it was served when we tested it.

## How we tested

### The game

Carranta is a four-player game of dice, trading, building and hidden cards. The first player to reach 10 points wins. An average player among equals wins 25% of games.

### What the models saw

For every decision, our software listed the legal moves with their computed consequences, such as how often a location produces. Trade offers were cut to a shortlist of at most 12. The models received only what a person in that chair could know. Forced moves were played without asking.

Here is a real question from Jev’s games against bot 1798, shortened. Jev has 9 points and needs one more to win. Opponent C offers a brick for its wheat.

```json
{
  "model": "jev-1.16.0",
  "state": {
    "moment": "a turn after the dice, when building and trading happen",
    "you": {
      "points": 9,
      "hand": "1 brick, 1 wood, 1 wheat",
      "next_builds": {
        "can_build": ["road"],
        "close_to": ["development card, still needs 1 wool, 1 ore"]
      }
    },
    "opponents_in_turn_order": [
      {
        "name": "opponent C",
        "points_showing": 5,
        "likely_hand": "1 brick, 1 wool"
      }
    ]
  },
  "questions": {
    "q0_0": {
      "type": "choice",
      "instructions": "opponent C offers `you` a trade. Should `you` take it? A good trade brings `you` closer to building something useful, and does not help an opponent who is close to winning more than it helps `you`.",
      "criteria": {
        "option_001": {
          "answer": "take the trade",
          "you_hand_over": "1 wheat",
          "you_receive": "1 brick",
          "your_hand_afterwards": {
            "can_build": ["road"],
            "close_to": []
          }
        },
        "option_002": {
          "answer": "refuse the trade",
          "your_hand_stays": {
            "can_build": ["road"],
            "close_to": ["development card, still needs 1 wool, 1 ore"]
          }
        }
      }
    }
  }
}
```

Jev refused, with a probability of 86% against 14% for taking the trade.

We left out the other two opponents, what the trade would leave opponent C with, a short summary of the rules, details such as production and ports, and the second copy of the question described below. The full version also says that the rules match those of a well-known published board game, so the models could draw on anything they already knew about it.

Both models got the same wording, facts and shortlist rules; only the format each interface requires differed. In all 95 openings we could compare from the solo tests, the first question was identical in content.

### Guarding against order bias

Models can favour options they read first. Each question was therefore asked twice within one request, the second time with the options in reverse order. We averaged the probabilities and played the highest-rated move.

### Three experiments

- **Against a simple bot.** One model against three copies of our rule-based “house” bot: 5 boards, 20 games per model.
- **Against our best bot.** One model against three copies of bot 1798, a small neural network that searches ahead, evolved by playing against other bots. We planned 25 boards, or 100 games, per model.
- **Head to head.** Two Jevs against two Lunas: 5 boards, each played twice with the sides swapping chairs.

In the first two experiments, every board was played from all four chairs, and both models played the same boards. This cancels out the advantage of a good seat.

### Statistics

Games on the same board are related, so we treat the board, not the game, as the unit of observation. Intervals are 95% confidence intervals from Student’s t distribution over boards. Comparisons between the models are paired by board, with exact sign-flip permutation tests. For the head-to-head we give an exact binomial test over games.

### Controls

Our software does some of the thinking by describing and shortlisting moves. To check how much, we had random choices play through the same menus against the house bot: they won 0 of 600 games. We also gave bot 1798 the solo chair with the same limited view of opponents’ cards as the models.

## Both models beat an even share against our best bot

<figure>
<div class="span" style="--c:#E8542F"><span>Jev<small>100 games</small></span><span class="on"><i class="even" style="left:35.7%"></i><i class="from" style="left:51.6%;width:31.1%"></i><i class="at" style="left:67.1%"></i></span><b>47%</b></div>
<div class="span" style="--c:#E8542F"><span>Jev<small>the 68 shared games</small></span><span class="on"><i class="even" style="left:35.7%"></i><i class="from" style="left:49.9%;width:43.1%"></i><i class="at" style="left:71.4%"></i></span><b>50%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Luna<small>68 games</small></span><span class="on"><i class="even" style="left:35.7%"></i><i class="from" style="left:36.1%;width:41.1%"></i><i class="at" style="left:56.7%"></i></span><b>40%</b></div>
<div class="span" style="--c:#6B5B4C"><span>Bot 1798<small>100 games, limited view</small></span><span class="on"><i class="even" style="left:35.7%"></i><i class="from" style="left:22.6%;width:20.6%"></i><i class="at" style="left:32.9%"></i></span><b>23%</b></div>
<figcaption>Share of games won against three copies of bot 1798, with 95% intervals. The scale runs from 0 to 70%. The dashed line marks 25%, an even share.</figcaption>
</figure>

Jev won 47 of 100 games (47%, interval 36–58%). Luna’s run ended early when our OpenAI key reached its spending limit. That left 17 complete boards, or 68 games, of which it won 27 (40%, interval 25–54%). Luna’s lower bound sits almost exactly on an even share, so its evidence is weaker.

Bot 1798 itself, playing under the models’ information limits, won 23 of 100.

## On the same boards, Jev finished higher

The fairest comparison uses the 68 games that both models completed from identical starting positions.

<figure>
<svg viewBox="0 0 333 274" role="img" aria-label="68 hexagons, one per paired game. Both models won 15, only Jev won 19, only Luna won 12, neither won 22.">
<polygon points="35.3,31.2 19.3,40.5 3.3,31.3 3.3,12.8 19.3,3.5 35.3,12.7" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="52.7,61.2 36.6,70.5 20.6,61.3 20.6,42.8 36.6,33.5 52.7,42.7" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="35.3,91.2 19.3,100.5 3.3,91.2 3.3,72.8 19.3,63.5 35.3,72.7" fill="#E8542F" stroke="#E8542F"/>
<polygon points="52.7,121.2 36.6,130.5 20.6,121.2 20.6,102.8 36.6,93.5 52.7,102.7" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="70.0,31.2 54.0,40.5 37.9,31.3 37.9,12.8 54.0,3.5 70.0,12.7" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="87.3,61.2 71.3,70.5 55.3,61.3 55.3,42.8 71.3,33.5 87.3,42.7" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="70.0,91.2 54.0,100.5 37.9,91.2 37.9,72.8 54.0,63.5 70.0,72.7" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="87.3,121.2 71.3,130.5 55.3,121.2 55.3,102.8 71.3,93.5 87.3,102.7" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="104.6,31.2 88.6,40.5 72.6,31.3 72.6,12.8 88.6,3.5 104.6,12.7" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="121.9,61.2 105.9,70.5 89.9,61.3 89.9,42.8 105.9,33.5 121.9,42.7" fill="#E8542F" stroke="#E8542F"/>
<polygon points="104.6,91.2 88.6,100.5 72.6,91.2 72.6,72.8 88.6,63.5 104.6,72.7" fill="#E8542F" stroke="#E8542F"/>
<polygon points="121.9,121.2 105.9,130.5 89.9,121.2 89.9,102.8 105.9,93.5 121.9,102.7" fill="#E8542F" stroke="#E8542F"/>
<polygon points="139.3,31.2 123.2,40.5 107.2,31.3 107.2,12.8 123.2,3.5 139.3,12.7" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="156.6,61.2 140.6,70.5 124.5,61.3 124.5,42.8 140.6,33.5 156.6,42.7" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="139.3,91.2 123.2,100.5 107.2,91.2 107.2,72.8 123.2,63.5 139.3,72.7" fill="#E8542F" stroke="#E8542F"/>
<polygon points="156.6,121.2 140.6,130.5 124.5,121.2 124.5,102.8 140.6,93.5 156.6,102.7" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="173.9,31.2 157.9,40.5 141.9,31.3 141.9,12.8 157.9,3.5 173.9,12.7" fill="#E8542F" stroke="#E8542F"/>
<polygon points="191.2,61.2 175.2,70.5 159.2,61.3 159.2,42.8 175.2,33.5 191.2,42.7" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="173.9,91.2 157.9,100.5 141.9,91.2 141.9,72.8 157.9,63.5 173.9,72.7" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="191.2,121.2 175.2,130.5 159.2,121.2 159.2,102.8 175.2,93.5 191.2,102.7" fill="#2CA7BA" stroke="#2CA7BA"/>
<polygon points="208.5,31.2 192.5,40.5 176.5,31.3 176.5,12.8 192.5,3.5 208.5,12.7" fill="#2CA7BA" stroke="#2CA7BA"/>
<polygon points="225.9,61.2 209.8,70.5 193.8,61.3 193.8,42.8 209.8,33.5 225.9,42.7" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="208.5,91.2 192.5,100.5 176.5,91.2 176.5,72.8 192.5,63.5 208.5,72.7" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="225.9,121.2 209.8,130.5 193.8,121.2 193.8,102.8 209.8,93.5 225.9,102.7" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="243.2,31.2 227.2,40.5 211.1,31.3 211.1,12.8 227.2,3.5 243.2,12.7" fill="#2CA7BA" stroke="#2CA7BA"/>
<polygon points="260.5,61.2 244.5,70.5 228.5,61.3 228.5,42.8 244.5,33.5 260.5,42.7" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="243.2,91.2 227.2,100.5 211.1,91.2 211.1,72.8 227.2,63.5 243.2,72.7" fill="#E8542F" stroke="#E8542F"/>
<polygon points="260.5,121.2 244.5,130.5 228.5,121.2 228.5,102.8 244.5,93.5 260.5,102.7" fill="#E8542F" stroke="#E8542F"/>
<polygon points="277.8,31.2 261.8,40.5 245.8,31.3 245.8,12.8 261.8,3.5 277.8,12.7" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="295.1,61.2 279.1,70.5 263.1,61.3 263.1,42.8 279.1,33.5 295.1,42.7" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="277.8,91.2 261.8,100.5 245.8,91.2 245.8,72.8 261.8,63.5 277.8,72.7" fill="#E8542F" stroke="#E8542F"/>
<polygon points="295.1,121.2 279.1,130.5 263.1,121.2 263.1,102.8 279.1,93.5 295.1,102.7" fill="#E8542F" stroke="#E8542F"/>
<polygon points="312.5,31.2 296.4,40.5 280.4,31.3 280.4,12.8 296.4,3.5 312.5,12.7" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="329.8,61.2 313.8,70.5 297.7,61.3 297.7,42.8 313.8,33.5 329.8,42.7" fill="#2CA7BA" stroke="#2CA7BA"/>
<polygon points="312.5,91.2 296.4,100.5 280.4,91.2 280.4,72.8 296.4,63.5 312.5,72.7" fill="#E8542F" stroke="#E8542F"/>
<polygon points="329.8,121.2 313.8,130.5 297.7,121.2 297.7,102.8 313.8,93.5 329.8,102.7" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="52.7,171.2 36.6,180.5 20.6,171.2 20.6,152.8 36.6,143.5 52.7,152.8" fill="#2CA7BA" stroke="#2CA7BA"/>
<polygon points="70.0,201.2 54.0,210.5 37.9,201.2 37.9,182.8 54.0,173.5 70.0,182.8" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="52.7,231.2 36.6,240.5 20.6,231.2 20.6,212.8 36.6,203.5 52.7,212.8" fill="#E8542F" stroke="#E8542F"/>
<polygon points="70.0,261.2 54.0,270.5 37.9,261.2 37.9,242.8 54.0,233.5 70.0,242.8" fill="#2CA7BA" stroke="#2CA7BA"/>
<polygon points="87.3,171.2 71.3,180.5 55.3,171.2 55.3,152.8 71.3,143.5 87.3,152.8" fill="#2CA7BA" stroke="#2CA7BA"/>
<polygon points="104.6,201.2 88.6,210.5 72.6,201.2 72.6,182.8 88.6,173.5 104.6,182.8" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="87.3,231.2 71.3,240.5 55.3,231.2 55.3,212.8 71.3,203.5 87.3,212.8" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="104.6,261.2 88.6,270.5 72.6,261.2 72.6,242.8 88.6,233.5 104.6,242.8" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="121.9,171.2 105.9,180.5 89.9,171.2 89.9,152.8 105.9,143.5 121.9,152.8" fill="#E8542F" stroke="#E8542F"/>
<polygon points="139.3,201.2 123.2,210.5 107.2,201.2 107.2,182.8 123.2,173.5 139.3,182.8" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="121.9,231.2 105.9,240.5 89.9,231.2 89.9,212.8 105.9,203.5 121.9,212.8" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="139.3,261.2 123.2,270.5 107.2,261.2 107.2,242.8 123.2,233.5 139.3,242.8" fill="#E8542F" stroke="#E8542F"/>
<polygon points="156.6,171.2 140.6,180.5 124.5,171.2 124.5,152.8 140.6,143.5 156.6,152.8" fill="#E8542F" stroke="#E8542F"/>
<polygon points="173.9,201.2 157.9,210.5 141.9,201.2 141.9,182.8 157.9,173.5 173.9,182.8" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="156.6,231.2 140.6,240.5 124.5,231.2 124.5,212.8 140.6,203.5 156.6,212.8" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="173.9,261.2 157.9,270.5 141.9,261.2 141.9,242.8 157.9,233.5 173.9,242.8" fill="#2CA7BA" stroke="#2CA7BA"/>
<polygon points="191.2,171.2 175.2,180.5 159.2,171.2 159.2,152.8 175.2,143.5 191.2,152.8" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="208.5,201.2 192.5,210.5 176.5,201.2 176.5,182.8 192.5,173.5 208.5,182.8" fill="#2CA7BA" stroke="#2CA7BA"/>
<polygon points="191.2,231.2 175.2,240.5 159.2,231.2 159.2,212.8 175.2,203.5 191.2,212.8" fill="#2CA7BA" stroke="#2CA7BA"/>
<polygon points="208.5,261.2 192.5,270.5 176.5,261.2 176.5,242.8 192.5,233.5 208.5,242.8" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="225.9,171.2 209.8,180.5 193.8,171.2 193.8,152.8 209.8,143.5 225.9,152.8" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="243.2,201.2 227.2,210.5 211.1,201.2 211.1,182.8 227.2,173.5 243.2,182.8" fill="#E8542F" stroke="#E8542F"/>
<polygon points="225.9,231.2 209.8,240.5 193.8,231.2 193.8,212.8 209.8,203.5 225.9,212.8" fill="#2CA7BA" stroke="#2CA7BA"/>
<polygon points="243.2,261.2 227.2,270.5 211.1,261.2 211.1,242.8 227.2,233.5 243.2,242.8" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="260.5,171.2 244.5,180.5 228.5,171.2 228.5,152.8 244.5,143.5 260.5,152.8" fill="#EFE8DA" stroke="#CDBFA8"/>
<polygon points="277.8,201.2 261.8,210.5 245.8,201.2 245.8,182.8 261.8,173.5 277.8,182.8" fill="#2CA7BA" stroke="#2CA7BA"/>
<polygon points="260.5,231.2 244.5,240.5 228.5,231.2 228.5,212.8 244.5,203.5 260.5,212.8" fill="#E8542F" stroke="#E8542F"/>
<polygon points="277.8,261.2 261.8,270.5 245.8,261.2 245.8,242.8 261.8,233.5 277.8,242.8" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="295.1,171.2 279.1,180.5 263.1,171.2 263.1,152.8 279.1,143.5 295.1,152.8" fill="#E8542F" stroke="#E8542F"/>
<polygon points="312.5,201.2 296.4,210.5 280.4,201.2 280.4,182.8 296.4,173.5 312.5,182.8" fill="#F5A81C" stroke="#F5A81C"/>
<polygon points="295.1,231.2 279.1,240.5 263.1,231.2 263.1,212.8 279.1,203.5 295.1,212.8" fill="#E8542F" stroke="#E8542F"/>
<polygon points="312.5,261.2 296.4,270.5 280.4,261.2 280.4,242.8 296.4,233.5 312.5,242.8" fill="#F5A81C" stroke="#F5A81C"/>
</svg>
<div class="hexkey"><span style="--c:#F5A81C">Both won: 15</span><span style="--c:#E8542F">Only Jev: 19</span><span style="--c:#2CA7BA">Only Luna: 12</span><span style="--c:#EFE8DA">Neither: 22</span></div>
<figcaption>Each hexagon is one starting position that both models played against three copies of our best bot. Each column is one board, played from all four chairs.</figcaption>
</figure>

| 68 paired games | Jev | Luna |
| --- | ---: | ---: |
| Games won | 34 (50%) | 27 (40%) |
| Average finishing place | 1.68 | 2.06 |
| Average points | 8.6 | 8.2 |
| Finished last | 1 | 10 |

The gap in wins, 10 percentage points, could be chance (interval for Luna minus Jev: −27 to +7 points; p = 0.29). The gap in finishing place is clearer: Luna finished 0.38 places lower on average (interval 0.01 to 0.75; p = 0.04). That is modest evidence for Jev, not proof. We looked at more than one measure, and a correction for that would take the result above the usual 0.05 threshold.

## The other two tests can’t separate them

**Against the house bot**, Jev won 18 of 20 games and Luna 17 of 20. Bot 1798, under the same limits and on the same boards, also won 17. This opponent is too weak to tell them apart.

**Head to head**, Luna won 7 games and Jev 3. That points the other way, but equally strong sides would produce a split at least this uneven about a third of the time (p = 0.34). Beating each other and beating bot 1798 may also call for different skills.

## Jev costs half as much

| Against bot 1798, same 68 games | Jev | Luna |
| --- | ---: | ---: |
| Cost per game | 2.5 cents | 4.9 cents |
| Input tokens per game | 601,000 | 492,000 |
| Decisions without a usable answer | 0 of 9,135 | 20 of 9,999 |

Luna used fewer tokens, but its higher price outweighs that. Costs are calculated from the token counts each provider reported, at list price.

In the head-to-head, where both ran under the same conditions, Jev averaged 0.19 seconds per decision and Luna 0.24, including the network. In the longer run Luna averaged 0.38 seconds, partly because we ran into OpenAI’s limit on tokens per minute. When no usable answer arrived, the house bot made that move; this affected 0.2% of Luna’s decisions.

## What these results can’t tell you

- **The samples are small.** Seventeen shared boards can reveal large differences, not subtle ones.
- **We built the questions while working with Jev** and then gave them to Luna unchanged. Wording tuned for Luna might improve its play.
- **We measured model and menu together.** Another way of describing moves could change the ranking.
- **Luna’s main run was cut short.** The spending limit, not the score, ended it. We dropped its one unfinished board, on which it had played three games and won one.
- **It is one game.** Nothing here ranks the models for other tasks.

## Our decision

We’re keeping Jev as the only hosted model in Carranta. The evidence on strength leans its way without settling the matter, but the difference in price is clear, and a fixed version means the opponent we tested is the one people will play. The more surprising result is that two general decision models, which we never trained for this game, won more than an even share against a bot evolved to play it.

## Recommendations for future research

- **Play more boards.** Judging by the spread we saw, reliably detecting a 10-point gap in wins would take about 85 shared boards, or 340 games per model. We had 17.
- **Fix the plan first.** Choose one main measure, the number of boards and the stopping rule before the first game, and set a budget that covers the whole run.
- **Repeat the head-to-head.** Ten games can’t show whether Luna’s 7–3 was luck or a real strength against Jev.
- **Vary the questions.** Test several wordings and shortlist lengths, including some tuned for Luna, to separate the model’s skill from the way we ask.
- **Give everyone the same view.** Let the opposing bots see only what the models see, so that all four chairs play with equal information.
- **Test against people.** Bots don’t show whether a model is fun, fair or hard to beat for a human player.
- **Retest over time.** Luna has no dated version, so its play may change. A small fixed set of boards, replayed regularly, would show it.
