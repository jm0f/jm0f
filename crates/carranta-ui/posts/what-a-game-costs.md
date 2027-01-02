title: What a game costs: our bots, Jev and Claude
date: 2027-01-02
by: The Carranta team
summary: Three very different kinds of player can sit at a Carranta table. Our own bots cost less than a tenth of a cent per game, Jev about two cents, and Claude almost five dollars.
---
## In short

- **Our own bots cost next to nothing.** A whole table of three costs less than a tenth of a cent per game.
- **Jev costs about 2 cents per game,** for one chair.
- **Claude costs about $4.74 per game,** for one chair. That’s roughly 200 times as much as Jev.
- **Paying more doesn’t clearly buy better play.** Claude held its own against our strongest bot, but ten games don’t show that it’s better.

## Three kinds of player

- **Our bots** are small programs on our own server. The strongest, [Planner v4 with play-outs](/blog/a-bot-that-tries-its-plans), tries its best plans out before it chooses.
- **Jev** is TypeSafe’s decision model. Our software lists the moves and describes them, and [Jev says how likely it is to choose each one](/blog/jev-and-luna).
- **Claude** is Anthropic’s general model. Here it’s Opus 5.6 at medium effort. It read the table and the legal moves as text, and decided for itself. [It won 3 of 10 games](/blog/claude-at-the-table).

## The bill

| Player | Cost per game | What we pay for |
| --- | ---: | --- |
| Three of our bots | under 0.1 cents | Time and memory on our server |
| Jev, one chair | 2.2 cents | Text read |
| Claude, one chair | $4.74 | Text read, stored and written |

For the price of one game with Claude, Jev could play about 200, and our bots could fill more than 4,000 tables.

## How we worked it out

### Our bots

We measured the server while Claude played against three of our bots. Over those games it used about 22 seconds of processor time per full-length game. At [Railway’s prices](https://docs.railway.com/reference/pricing/plans), that’s about 0.02 cents.

Memory added about 0.07 cents. That’s on the high side, because it includes long pauses when the tables were open but nobody was playing. Both figures cover everything the site did in that time, not only the bots.

Training isn’t included. The planner’s took [about an hour and a half on one laptop](/blog/a-bot-that-plans-its-turn).

### Jev

Jev’s latest 40 games, against three planners, cost 89 cents in total, or 2.2 cents each. In [our first test](/blog/jev-and-luna) it was 2.5 cents. TypeSafe charges for the text Jev reads, not for its answers.

### Claude

We counted the tokens in Claude’s ten games and applied [Anthropic’s list prices](https://platform.claude.com/docs/en/about-claude/pricing) for Opus 5.6. A token is a piece of text, often a short word. The games themselves ran on a subscription and some prepaid credit, so $4.74 is what they would cost at list price, not what we paid.

| Average per game | Tokens | Price per million | Cost |
| --- | ---: | ---: | ---: |
| Read again from storage | 12,500,000 | $0.20 | $2.50 |
| Stored for later | 320,000 | $5.00 | $1.60 |
| Written by Claude | 32,000 | $20.00 | $0.64 |
| **Total** |  |  | **$4.74** |

The cheapest game cost $3.03 and the dearest $7.02.

## Why Claude costs so much more

**It reads the whole game again at every step.** Claude played each game as one long conversation. Every time it acts, everything so far is read again. That happened about 107 times per game, and the conversation kept growing. What Claude wrote itself is only an eighth of the bill.

**Jev starts afresh with every question.** It only gets a description of the situation and a short list of options. Our software does part of the thinking before Jev is asked.

**Claude’s price per token is higher too.** New text costs $4 per million tokens, against $0.042 for Jev. Reading stored text again costs only $0.20, and without that discount a game would have cost about $52.

**Our pauses made it worse.** Eight games were interrupted, and picking one up again meant storing much of the conversation anew. The two games played in one go cost $3.15 and $3.78.

## Is it worth it?

| Player | Opponents | Games | Wins |
| --- | --- | ---: | ---: |
| Jev | Three planners | 40 | 5 |
| Claude | Three planners with play-outs | 10 | 3 |

An even share is 25%. Claude did better against a slightly stronger opponent, but the games were on different boards and ten is a small number. We can’t rule out that the difference is chance.

For a seat at an ordinary table, our own bots are the clear choice: they’re our strongest proven players, and they cost almost nothing. Jev is cheap enough to test over hundreds of games. Claude is the most expensive way we’ve found to play, but it needed no training from us, and no help in comparing its moves.

It could be made cheaper. A shorter memory, or a fresh start every turn, would cut most of the reading. We haven’t tried how well it would play that way.

*Update: we’ve now tried it. [It read far less, but didn’t get cheaper](/blog/a-leaner-claude).*

*Claude helped with this comparison: it collected the numbers and wrote this post with us.*
