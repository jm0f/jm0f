title: How we rank players
date: 2027-01-01
by: The Carranta team
summary: Finished games change the ratings of everyone at the table. This is how those ratings work, where they can mislead, and how we checked that we calculate them correctly.
---
## In short

- **Every place counts.** Coming second is better for your rating than coming fourth.
- **Who you play matters.** Beating strong opponents earns more than beating weak ones.
- **We show a cautious number.** It starts at 0 and usually climbs as you play, partly because we become surer of it.
- **The standings are ordered by skill alone.** After 10 games, playing more doesn’t raise your place by itself.
- **People and bots share one ranking.**
- **We checked the calculation** against OpenSkill, a public rating library. Over 28,800 games, every rating matched, apart from rounding.

## Two numbers for each player

Chess ratings are usually based on Elo, which was designed for two players. Carranta has three or four at a table, so we use a method made for games with any number of players. It was published by Ruby Weng and Chih-Jen Lin in 2011, and it belongs to the same family as TrueSkill, the system Microsoft built for Halo.

For each player, it keeps two numbers:

- **Skill:** our best guess at how well you play. Everybody starts at 25.
- **Uncertainty:** how unsure we are of that guess. Everybody starts at about 8.3, which is very unsure.

The rating you see is **your skill minus three times your uncertainty**. For a new player that is 25 − 25 = 0. It’s a level we’re fairly confident you’re above, so one lucky win can’t put a newcomer at the top.

## What a game does

When a game ends, we put the players in order. The winner comes first, and the others follow by victory points. Players with equal points share a place.

Here is what happens when four new players finish their first game:

| Place | Skill | Uncertainty | Rating |
| --- | ---: | ---: | ---: |
| First | 27.8 | 8.3 | 3.0 |
| Second | 26.6 | 8.2 | 2.0 |
| Third | 24.7 | 8.1 | 0.4 |
| Fourth | 21.0 | 8.1 | −3.3 |

Second place gains almost as much as first. With four players of equal strength, both did better than we expected.

Opponents matter too. Take a strong player with a skill of 32, at a table with three players at 25, when we know all four fairly well (an uncertainty of 2):

- If the strong player **wins**, their skill rises by 0.3. We expected that.
- If they come **last**, it falls by 0.7.

The more certain we are about a player, the less one game changes their skill.

## Which games count

A game counts if somebody won it, and at least one person was still at the table at the end.

The standings also count games between bots, if somebody won them. In January 2027 we had our eight best bots play 750 of these, so that each of them has enough games for a place. Each lobby had four different bots.

If you leave early, the game still counts for you, at the place your seat finishes in. Otherwise the best move in a losing game would be to close the tab.

Each bot version has its own rating, in the same ranking as everybody else. In a game’s report, if the same bot sits in several chairs, each copy is rated separately.

You can find the ratings in the **Ratings** tab of a game’s report. It shows each player’s rating and rank before and after that game.

## Two ways to order the standings

The [statistics page](/corpus) opens on the **Standings**, which list players **by skill**. You can switch them to **by games played**, which shows who is most active, along with their average points and conversion.

Here is how the skill order works:

- **The order is skill alone**, without subtracting the uncertainty. The cautious rating rises as we become surer of you, so ordering by it would keep favouring people who play a lot.
- **You need 10 rated games to get a place.** One lucky win can move a newcomer a long way. Until then you’re listed as provisional, below everybody with a place.
- **The uncertainty is still shown**, next to the skill. If two players are close and the uncertainty is large, don’t read much into who is ahead. Ten games is a compromise, and places can still change a lot after it.
- **Each bot version is one player here**, however many chairs it has. We average the change over its copies and count one game. Games where every chair has the same bot version don’t count, because they don’t compare it with anybody.

The skill here can differ from the one in a game’s report. The report only uses games with a person at the table. The standings also use games between bots, and work out skill separately for each kind of market. Games under earlier rules count towards the same skill.

## Checking the calculation

We wrote this code ourselves, and a small mistake in it would be hard to notice. The ratings would still look reasonable. So we ran the same games through our code and through [OpenSkill](https://openskill.me), a public library that implements the same method.

| Games | Number |
| --- | ---: |
| Played by our bots in earlier tests | 24,800 |
| Made up, to cover unusual cases | 4,000 |
| **Total** | **28,800** |
| Of these, with a shared place | 13,313 |

No rating differed by more than rounding. A few of OpenSkill’s answers are now part of our automatic tests, so we’ll notice if a later change breaks something.

This shows that we calculate the method correctly. It doesn’t show that it’s the best method for Carranta.

## Where ratings can mislead

- **Playing more raises your number.** In a simulation where four equal players took turns winning, everybody’s rating was around 8 after 20 games and around 18 after 200. Their skill hardly moved. We had only become surer of it. So be careful when comparing somebody new with somebody who has played a lot.
- **Dice matter.** A good player can lose several games in a row. The method expects some luck, but it takes many games to even out.
- **Points aren’t always the goal.** Places below first are decided by points, but a player who takes risks to win may finish with fewer. The ratings count that as playing worse.
- **Rules change.** We recently [changed three rules](/blog/the-rules). Games played before and after count towards the same ranking.
