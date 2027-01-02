title: 117 million games on a laptop: how we trained our bots
date: 2026-12-31
by: The Carranta team
summary: Thirteen training runs, 12,811 generations and one MacBook. How the bots learned to play, how we chose between them, and what we got wrong along the way.
---
## In short

- **Our bots evolved.** Nobody taught them strategy. Small neural networks played each other, the better ones had offspring, and we repeated that for 12,811 generations over 117 million games, on one laptop.
- **It worked.** Alone against three copies of our hand-written house bot, where an even share is 25%, the first bot we released wins 23% of games and the best ones about 75%.
- **Measuring was harder than training.** Our scoreboard misled us more than once, and most of our big decisions were about how to compare two bots fairly.
- **One of the biggest gains wasn’t training at all.** Letting a finished network look one move further ahead lifted one bot’s wins from 55.5% to 64.8%.
- **There is no single best bot.** Bot 1798, our default, beats the other finalists head to head, but another bot is better against weak opponents.

## Where we started

Carranta is a four-player game of dice, trading, building and hidden cards. The first player to reach 10 points wins.

The first opponent was the **house bot**. It follows rules we wrote by hand: it scores each possible move with fixed weights for points, production, roads, cards and so on, and plays the highest. It’s decent, and it never changes, which made it the measuring stick for everything that followed.

We wanted something stronger without renting a cluster. On 13 August 2026 we ran the numbers. Two results shaped the whole project:

- **Games are cheap.** On the machine we tested, one processor core played more than 500 house-bot games per second.
- **Certainty is expensive.** Spotting a large change in a bot’s play took 37 paired trials. Spotting a small one took 26,859. Halving the difference you want to see takes four times as many games.

Carranta belongs to the same family of trading and settlement games as CATAN, so this may interest anyone working on a CATAN bot, or on AI that plans its turns in games like it. We haven’t tested ours against bots made for that game.

*CATAN is a trademark of CATAN GmbH, which has no connection with Carranta and hasn’t endorsed it.*

## Why evolution

The usual route is reinforcement learning, which learns from every decision in a game. Evolution learns only from the result, so it wastes most of what a game could teach. We chose it anyway: it needs no graphics card, it runs on every core at once, and the networks stay small enough to run in our game server for almost nothing.

We took it in two steps. First we evolved only the house bot’s 15 weights. That improved it a little within a few generations and then stalled, but it let us build and test the training system. Then we moved to **NEAT**, a method that evolves the shape of a network as well as its weights. Networks start with no hidden layers. Mutations add connections and nodes, and similar networks compete within their own “species”, so that a new idea gets time to improve.

### What a network does

A network looks at a position, described as a list of numbers we call **senses**, and returns a single score. To choose a move, the bot scores the position each legal move would lead to, and plays the best. It sees only what a person in that chair could know: if a move would draw a hidden card, it is scored without looking at the card.

We gave the networks 32 senses to begin with, such as points, production, cards in hand and the strongest rival’s position. We didn’t give them the raw board, because NEAT copes badly with hundreds of inputs.

### A real one

This is the whole brain of bot 196, which we’ll meet again in chapter 6. The first networks had only direct lines from the senses to the score. The six nodes in the middle evolved.

<figure>
<svg class="net" viewBox="0 0 450 558" role="img" aria-label="The network of bot 196. 38 senses in nine groups, including a constant, on the left. 49 connections lead to one score on the right, most of them directly and some through six nodes in between.">
<g class="all">
<path d="M136 117.0C280 117.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="0.70" stroke-opacity="0.7"/>
<path d="M136 48.5C280 48.5 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="0.72" stroke-opacity="0.7"/>
<path d="M136 220.0C280 220.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="0.75" stroke-opacity="0.7"/>
<path d="M136 83.0C228 83.0 228 150.0 320 150.0" fill="none" stroke="#2CA7BA" stroke-width="0.77" stroke-opacity="0.7"/>
<path d="M136 163.0C280 163.0 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="0.84" stroke-opacity="0.7"/>
<path d="M136 128.5C186 128.5 186 120.0 235 120.0" fill="none" stroke="#2CA7BA" stroke-width="0.85" stroke-opacity="0.7"/>
<path d="M136 197.0C280 197.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="0.87" stroke-opacity="0.7"/>
<path d="M136 208.5C280 208.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="0.89" stroke-opacity="0.7"/>
<path d="M136 71.5C280 71.5 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="0.90" stroke-opacity="0.7"/>
<path d="M136 471.0C280 471.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="0.91" stroke-opacity="0.7"/>
<path d="M136 380.0C186 380.0 186 120.0 235 120.0" fill="none" stroke="#2CA7BA" stroke-width="0.93" stroke-opacity="0.7"/>
<path d="M136 448.0C280 448.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="0.93" stroke-opacity="0.7"/>
<path d="M136 83.0C280 83.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.09" stroke-opacity="0.7"/>
<path d="M255 430.0C340 430.0 340 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.12" stroke-opacity="0.7"/>
<path d="M136 140.0C280 140.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.15" stroke-opacity="0.7"/>
<path d="M136 402.5C280 402.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.16" stroke-opacity="0.7"/>
<path d="M235 190.0C330 190.0 330 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.19" stroke-opacity="0.7"/>
<path d="M136 357.0C203 357.0 203 335.0 270 335.0" fill="none" stroke="#E8542F" stroke-width="1.22" stroke-opacity="0.7"/>
<path d="M136 368.5C280 368.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.29" stroke-opacity="0.7"/>
<path d="M136 516.5C280 516.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.34" stroke-opacity="0.7"/>
<path d="M136 231.5C280 231.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.43" stroke-opacity="0.7"/>
<path d="M136 357.0C280 357.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.43" stroke-opacity="0.7"/>
<path d="M320 150.0C372 150.0 372 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.48" stroke-opacity="0.7"/>
<path d="M136 345.5C280 345.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.52" stroke-opacity="0.7"/>
<path d="M136 459.5C280 459.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.55" stroke-opacity="0.7"/>
<path d="M325 262.0C375 262.0 375 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.59" stroke-opacity="0.7"/>
<path d="M136 151.5C280 151.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.61" stroke-opacity="0.7"/>
<path d="M235 190.0C278 190.0 278 150.0 320 150.0" fill="none" stroke="#2CA7BA" stroke-width="1.62" stroke-opacity="0.7"/>
<path d="M136 174.5C280 174.5 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="1.63" stroke-opacity="0.7"/>
<path d="M136 300.0C280 300.0 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="1.65" stroke-opacity="0.7"/>
<path d="M136 83.0C186 83.0 186 190.0 235 190.0" fill="none" stroke="#2CA7BA" stroke-width="1.66" stroke-opacity="0.7"/>
<path d="M136 482.5C196 482.5 196 430.0 255 430.0" fill="none" stroke="#E8542F" stroke-width="1.68" stroke-opacity="0.7"/>
<path d="M270 335.0C348 335.0 348 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.68" stroke-opacity="0.7"/>
<path d="M235 120.0C330 120.0 330 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="1.72" stroke-opacity="0.7"/>
<path d="M136 94.5C280 94.5 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="1.80" stroke-opacity="0.7"/>
<path d="M136 334.0C280 334.0 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="1.84" stroke-opacity="0.7"/>
<path d="M136 539.0C280 539.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.87" stroke-opacity="0.7"/>
<path d="M136 380.0C280 380.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.97" stroke-opacity="0.7"/>
<path d="M235 190.0C280 190.0 280 262.0 325 262.0" fill="none" stroke="#2CA7BA" stroke-width="2.09" stroke-opacity="0.7"/>
<path d="M136 414.0C280 414.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="2.19" stroke-opacity="0.7"/>
<path d="M136 37.0C280 37.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="2.24" stroke-opacity="0.7"/>
<path d="M136 60.0C280 60.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="2.32" stroke-opacity="0.7"/>
<path d="M136 288.5C280 288.5 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="2.35" stroke-opacity="0.7"/>
<path d="M136 163.0C186 163.0 186 120.0 235 120.0" fill="none" stroke="#2CA7BA" stroke-width="2.75" stroke-opacity="0.7"/>
<path d="M136 505.0C280 505.0 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="2.92" stroke-opacity="0.7"/>
<path d="M136 265.5C186 265.5 186 190.0 235 190.0" fill="none" stroke="#2CA7BA" stroke-width="3.08" stroke-opacity="0.7"/>
<path d="M136 277.0C280 277.0 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="3.46" stroke-opacity="0.7"/>
<path d="M136 380.0C203 380.0 203 335.0 270 335.0" fill="none" stroke="#E8542F" stroke-width="4.23" stroke-opacity="0.7"/>
<path d="M136 25.5C280 25.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="4.58" stroke-opacity="0.7"/>
<circle cx="136" cy="14.0" r="3.6" fill="#FBF7EF" stroke="#6B5B4C"/>
<circle cx="136" cy="25.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="37.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="48.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="60.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="71.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="83.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="94.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="117.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="128.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="140.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="151.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="163.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="174.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="197.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="208.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="220.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="231.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="243.0" r="3.6" fill="#FBF7EF" stroke="#6B5B4C"/>
<circle cx="136" cy="265.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="277.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="288.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="300.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="322.5" r="3.6" fill="#FBF7EF" stroke="#6B5B4C"/>
<circle cx="136" cy="334.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="345.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="357.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="368.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="380.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="402.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="414.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="425.5" r="3.6" fill="#FBF7EF" stroke="#6B5B4C"/>
<circle cx="136" cy="448.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="459.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="471.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="482.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="505.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="516.5" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="136" cy="539.0" r="3.6" fill="#6B5B4C" stroke="#6B5B4C"/>
<circle cx="235" cy="190" r="7" fill="#F5A81C" stroke="#6B5B4C"/>
<circle cx="235" cy="120" r="7" fill="#F5A81C" stroke="#6B5B4C"/>
<circle cx="270" cy="335" r="7" fill="#F5A81C" stroke="#6B5B4C"/>
<circle cx="320" cy="150" r="7" fill="#F5A81C" stroke="#6B5B4C"/>
<circle cx="325" cy="262" r="7" fill="#F5A81C" stroke="#6B5B4C"/>
<circle cx="255" cy="430" r="7" fill="#F5A81C" stroke="#6B5B4C"/>
<circle cx="425" cy="278.8" r="11" fill="#33261B"/><text x="425" y="306.8" font-size="14" text-anchor="middle" fill="#33261B">Score</text>
<text x="124" y="58.8" font-size="14" text-anchor="end" fill="#6B5B4C">My position</text>
<text x="124" y="150.2" font-size="14" text-anchor="end" fill="#6B5B4C">My hand</text>
<text x="124" y="224.5" font-size="14" text-anchor="end" fill="#6B5B4C">My production</text>
<text x="124" y="287.2" font-size="14" text-anchor="end" fill="#6B5B4C">The leader</text>
<text x="124" y="355.8" font-size="14" text-anchor="end" fill="#6B5B4C">Bank and offers</text>
<text x="124" y="418.5" font-size="14" text-anchor="end" fill="#6B5B4C">This move</text>
<text x="124" y="469.8" font-size="14" text-anchor="end" fill="#6B5B4C">My open spots</text>
<text x="124" y="515.2" font-size="14" text-anchor="end" fill="#6B5B4C">Leader’s spots</text>
<text x="124" y="543.5" font-size="14" text-anchor="end" fill="#6B5B4C">Constant</text>
</g>
<g class="sense"><rect x="0" y="8.2" width="148" height="11.5" fill="transparent"/><g class="tip"><circle cx="136" cy="14.0" r="5.5" fill="#33261B"/><rect x="148" y="2.0" width="154" height="24" rx="6" fill="#33261B"/><text x="156" y="18.5" font-size="13" fill="#FBF7EF">My points (not used)</text></g></g>
<g class="sense"><rect x="0" y="19.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 25.5C280 25.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="4.58" stroke-opacity="1"/><circle cx="136" cy="25.5" r="5.5" fill="#33261B"/><rect x="148" y="13.5" width="147" height="24" rx="6" fill="#33261B"/><text x="156" y="30.0" font-size="13" fill="#FBF7EF">My total production</text></g></g>
<g class="sense"><rect x="0" y="31.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 37.0C280 37.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="2.24" stroke-opacity="1"/><circle cx="136" cy="37.0" r="5.5" fill="#33261B"/><rect x="148" y="25.0" width="209" height="24" rx="6" fill="#33261B"/><text x="156" y="41.5" font-size="13" fill="#FBF7EF">How many resources I produce</text></g></g>
<g class="sense"><rect x="0" y="42.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 48.5C280 48.5 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="0.72" stroke-opacity="1"/><circle cx="136" cy="48.5" r="5.5" fill="#33261B"/><rect x="148" y="36.5" width="71" height="24" rx="6" fill="#33261B"/><text x="156" y="53.0" font-size="13" fill="#FBF7EF">My ports</text></g></g>
<g class="sense"><rect x="0" y="54.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 60.0C280 60.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="2.32" stroke-opacity="1"/><circle cx="136" cy="60.0" r="5.5" fill="#33261B"/><rect x="148" y="48.0" width="120" height="24" rx="6" fill="#33261B"/><text x="156" y="64.5" font-size="13" fill="#FBF7EF">My longest road</text></g></g>
<g class="sense"><rect x="0" y="65.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 71.5C280 71.5 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="0.90" stroke-opacity="1"/><circle cx="136" cy="71.5" r="5.5" fill="#33261B"/><rect x="148" y="59.5" width="147" height="24" rx="6" fill="#33261B"/><text x="156" y="76.0" font-size="13" fill="#FBF7EF">Militia I’ve played</text></g></g>
<g class="sense"><rect x="0" y="77.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 83.0C280 83.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.09" stroke-opacity="1"/><path d="M136 83.0C186 83.0 186 190.0 235 190.0" fill="none" stroke="#2CA7BA" stroke-width="1.66" stroke-opacity="1"/><path d="M136 83.0C228 83.0 228 150.0 320 150.0" fill="none" stroke="#2CA7BA" stroke-width="0.77" stroke-opacity="1"/><circle cx="136" cy="83.0" r="5.5" fill="#33261B"/><rect x="148" y="71.0" width="182" height="24" rx="6" fill="#33261B"/><text x="156" y="87.5" font-size="13" fill="#FBF7EF">Development cards I hold</text></g></g>
<g class="sense"><rect x="0" y="88.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 94.5C280 94.5 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="1.80" stroke-opacity="1"/><circle cx="136" cy="94.5" r="5.5" fill="#33261B"/><rect x="148" y="82.5" width="292" height="24" rx="6" fill="#33261B"/><text x="156" y="99.0" font-size="13" fill="#FBF7EF">Settlements and cities I can still build</text></g></g>
<g class="sense"><rect x="0" y="111.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 117.0C280 117.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="0.70" stroke-opacity="1"/><circle cx="136" cy="117.0" r="5.5" fill="#33261B"/><rect x="148" y="105.0" width="126" height="24" rx="6" fill="#33261B"/><text x="156" y="121.5" font-size="13" fill="#FBF7EF">Brick in my hand</text></g></g>
<g class="sense"><rect x="0" y="122.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 128.5C186 128.5 186 120.0 235 120.0" fill="none" stroke="#2CA7BA" stroke-width="0.85" stroke-opacity="1"/><circle cx="136" cy="128.5" r="5.5" fill="#33261B"/><rect x="148" y="116.5" width="120" height="24" rx="6" fill="#33261B"/><text x="156" y="133.0" font-size="13" fill="#FBF7EF">Wood in my hand</text></g></g>
<g class="sense"><rect x="0" y="134.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 140.0C280 140.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.15" stroke-opacity="1"/><circle cx="136" cy="140.0" r="5.5" fill="#33261B"/><rect x="148" y="128.0" width="120" height="24" rx="6" fill="#33261B"/><text x="156" y="144.5" font-size="13" fill="#FBF7EF">Wool in my hand</text></g></g>
<g class="sense"><rect x="0" y="145.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 151.5C280 151.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.61" stroke-opacity="1"/><circle cx="136" cy="151.5" r="5.5" fill="#33261B"/><rect x="148" y="139.5" width="126" height="24" rx="6" fill="#33261B"/><text x="156" y="156.0" font-size="13" fill="#FBF7EF">Wheat in my hand</text></g></g>
<g class="sense"><rect x="0" y="157.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 163.0C280 163.0 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="0.84" stroke-opacity="1"/><path d="M136 163.0C186 163.0 186 120.0 235 120.0" fill="none" stroke="#2CA7BA" stroke-width="2.75" stroke-opacity="1"/><circle cx="136" cy="163.0" r="5.5" fill="#33261B"/><rect x="148" y="151.0" width="113" height="24" rx="6" fill="#33261B"/><text x="156" y="167.5" font-size="13" fill="#FBF7EF">Ore in my hand</text></g></g>
<g class="sense"><rect x="0" y="168.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 174.5C280 174.5 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="1.63" stroke-opacity="1"/><circle cx="136" cy="174.5" r="5.5" fill="#33261B"/><rect x="148" y="162.5" width="244" height="24" rx="6" fill="#33261B"/><text x="156" y="179.0" font-size="13" fill="#FBF7EF">My cards above the limit of seven</text></g></g>
<g class="sense"><rect x="0" y="191.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 197.0C280 197.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="0.87" stroke-opacity="1"/><circle cx="136" cy="197.0" r="5.5" fill="#33261B"/><rect x="148" y="185.0" width="147" height="24" rx="6" fill="#33261B"/><text x="156" y="201.5" font-size="13" fill="#FBF7EF">My brick production</text></g></g>
<g class="sense"><rect x="0" y="202.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 208.5C280 208.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="0.89" stroke-opacity="1"/><circle cx="136" cy="208.5" r="5.5" fill="#33261B"/><rect x="148" y="196.5" width="140" height="24" rx="6" fill="#33261B"/><text x="156" y="213.0" font-size="13" fill="#FBF7EF">My wood production</text></g></g>
<g class="sense"><rect x="0" y="214.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 220.0C280 220.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="0.75" stroke-opacity="1"/><circle cx="136" cy="220.0" r="5.5" fill="#33261B"/><rect x="148" y="208.0" width="140" height="24" rx="6" fill="#33261B"/><text x="156" y="224.5" font-size="13" fill="#FBF7EF">My wool production</text></g></g>
<g class="sense"><rect x="0" y="225.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 231.5C280 231.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.43" stroke-opacity="1"/><circle cx="136" cy="231.5" r="5.5" fill="#33261B"/><rect x="148" y="219.5" width="147" height="24" rx="6" fill="#33261B"/><text x="156" y="236.0" font-size="13" fill="#FBF7EF">My wheat production</text></g></g>
<g class="sense"><rect x="0" y="237.2" width="148" height="11.5" fill="transparent"/><g class="tip"><circle cx="136" cy="243.0" r="5.5" fill="#33261B"/><rect x="148" y="231.0" width="209" height="24" rx="6" fill="#33261B"/><text x="156" y="247.5" font-size="13" fill="#FBF7EF">My ore production (not used)</text></g></g>
<g class="sense"><rect x="0" y="259.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 265.5C186 265.5 186 190.0 235 190.0" fill="none" stroke="#2CA7BA" stroke-width="3.08" stroke-opacity="1"/><circle cx="136" cy="265.5" r="5.5" fill="#33261B"/><rect x="148" y="253.5" width="147" height="24" rx="6" fill="#33261B"/><text x="156" y="270.0" font-size="13" fill="#FBF7EF">The leader’s points</text></g></g>
<g class="sense"><rect x="0" y="271.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 277.0C280 277.0 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="3.46" stroke-opacity="1"/><circle cx="136" cy="277.0" r="5.5" fill="#33261B"/><rect x="148" y="265.0" width="175" height="24" rx="6" fill="#33261B"/><text x="156" y="281.5" font-size="13" fill="#FBF7EF">The leader’s production</text></g></g>
<g class="sense"><rect x="0" y="282.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 288.5C280 288.5 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="2.35" stroke-opacity="1"/><circle cx="136" cy="288.5" r="5.5" fill="#33261B"/><rect x="148" y="276.5" width="188" height="24" rx="6" fill="#33261B"/><text x="156" y="293.0" font-size="13" fill="#FBF7EF">The leader’s longest road</text></g></g>
<g class="sense"><rect x="0" y="294.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 300.0C280 300.0 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="1.65" stroke-opacity="1"/><circle cx="136" cy="300.0" r="5.5" fill="#33261B"/><rect x="148" y="288.0" width="216" height="24" rx="6" fill="#33261B"/><text x="156" y="304.5" font-size="13" fill="#FBF7EF">Militia the leader has played</text></g></g>
<g class="sense"><rect x="0" y="316.8" width="148" height="11.5" fill="transparent"/><g class="tip"><circle cx="136" cy="322.5" r="5.5" fill="#33261B"/><rect x="148" y="310.5" width="244" height="24" rx="6" fill="#33261B"/><text x="156" y="327.0" font-size="13" fill="#FBF7EF">Brick left in the bank (not used)</text></g></g>
<g class="sense"><rect x="0" y="328.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 334.0C280 334.0 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="1.84" stroke-opacity="1"/><circle cx="136" cy="334.0" r="5.5" fill="#33261B"/><rect x="148" y="322.0" width="161" height="24" rx="6" fill="#33261B"/><text x="156" y="338.5" font-size="13" fill="#FBF7EF">Wood left in the bank</text></g></g>
<g class="sense"><rect x="0" y="339.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 345.5C280 345.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.52" stroke-opacity="1"/><circle cx="136" cy="345.5" r="5.5" fill="#33261B"/><rect x="148" y="333.5" width="161" height="24" rx="6" fill="#33261B"/><text x="156" y="350.0" font-size="13" fill="#FBF7EF">Wool left in the bank</text></g></g>
<g class="sense"><rect x="0" y="351.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 357.0C280 357.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.43" stroke-opacity="1"/><path d="M136 357.0C203 357.0 203 335.0 270 335.0" fill="none" stroke="#E8542F" stroke-width="1.22" stroke-opacity="1"/><circle cx="136" cy="357.0" r="5.5" fill="#33261B"/><rect x="148" y="345.0" width="168" height="24" rx="6" fill="#33261B"/><text x="156" y="361.5" font-size="13" fill="#FBF7EF">Wheat left in the bank</text></g></g>
<g class="sense"><rect x="0" y="362.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 368.5C280 368.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.29" stroke-opacity="1"/><circle cx="136" cy="368.5" r="5.5" fill="#33261B"/><rect x="148" y="356.5" width="154" height="24" rx="6" fill="#33261B"/><text x="156" y="373.0" font-size="13" fill="#FBF7EF">Ore left in the bank</text></g></g>
<g class="sense"><rect x="0" y="374.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 380.0C280 380.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.97" stroke-opacity="1"/><path d="M136 380.0C203 380.0 203 335.0 270 335.0" fill="none" stroke="#E8542F" stroke-width="4.23" stroke-opacity="1"/><path d="M136 380.0C186 380.0 186 120.0 235 120.0" fill="none" stroke="#2CA7BA" stroke-width="0.93" stroke-opacity="1"/><circle cx="136" cy="380.0" r="5.5" fill="#33261B"/><rect x="148" y="368.0" width="133" height="24" rx="6" fill="#33261B"/><text x="156" y="384.5" font-size="13" fill="#FBF7EF">Open trade offers</text></g></g>
<g class="sense"><rect x="0" y="396.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 402.5C280 402.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.16" stroke-opacity="1"/><circle cx="136" cy="402.5" r="5.5" fill="#33261B"/><rect x="148" y="390.5" width="216" height="24" rx="6" fill="#33261B"/><text x="156" y="407.0" font-size="13" fill="#FBF7EF">I’m buying a development card</text></g></g>
<g class="sense"><rect x="0" y="408.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 414.0C280 414.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="2.19" stroke-opacity="1"/><circle cx="136" cy="414.0" r="5.5" fill="#33261B"/><rect x="148" y="402.0" width="230" height="24" rx="6" fill="#33261B"/><text x="156" y="418.5" font-size="13" fill="#FBF7EF">Cards the robber’s victim holds</text></g></g>
<g class="sense"><rect x="0" y="419.8" width="148" height="11.5" fill="transparent"/><g class="tip"><circle cx="136" cy="425.5" r="5.5" fill="#33261B"/><rect x="148" y="413.5" width="271" height="24" rx="6" fill="#33261B"/><text x="156" y="430.0" font-size="13" fill="#FBF7EF">Offers I’ve made this turn (not used)</text></g></g>
<g class="sense"><rect x="0" y="442.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 448.0C280 448.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="0.93" stroke-opacity="1"/><circle cx="136" cy="448.0" r="5.5" fill="#33261B"/><rect x="148" y="436.0" width="209" height="24" rx="6" fill="#33261B"/><text x="156" y="452.5" font-size="13" fill="#FBF7EF">Best spot I can build on now</text></g></g>
<g class="sense"><rect x="0" y="453.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 459.5C280 459.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.55" stroke-opacity="1"/><circle cx="136" cy="459.5" r="5.5" fill="#33261B"/><rect x="148" y="447.5" width="175" height="24" rx="6" fill="#33261B"/><text x="156" y="464.0" font-size="13" fill="#FBF7EF">Best spot one road away</text></g></g>
<g class="sense"><rect x="0" y="465.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 471.0C280 471.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="0.91" stroke-opacity="1"/><circle cx="136" cy="471.0" r="5.5" fill="#33261B"/><rect x="148" y="459.0" width="182" height="24" rx="6" fill="#33261B"/><text x="156" y="475.5" font-size="13" fill="#FBF7EF">Best spot two roads away</text></g></g>
<g class="sense"><rect x="0" y="476.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 482.5C196 482.5 196 430.0 255 430.0" fill="none" stroke="#E8542F" stroke-width="1.68" stroke-opacity="1"/><circle cx="136" cy="482.5" r="5.5" fill="#33261B"/><rect x="148" y="470.5" width="195" height="24" rx="6" fill="#33261B"/><text x="156" y="487.0" font-size="13" fill="#FBF7EF">Good spots within one road</text></g></g>
<g class="sense"><rect x="0" y="499.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 505.0C280 505.0 280 278.8 425 278.8" fill="none" stroke="#2CA7BA" stroke-width="2.92" stroke-opacity="1"/><circle cx="136" cy="505.0" r="5.5" fill="#33261B"/><rect x="148" y="493.0" width="168" height="24" rx="6" fill="#33261B"/><text x="156" y="509.5" font-size="13" fill="#FBF7EF">Leader’s best spot now</text></g></g>
<g class="sense"><rect x="0" y="510.8" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 516.5C280 516.5 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.34" stroke-opacity="1"/><circle cx="136" cy="516.5" r="5.5" fill="#33261B"/><rect x="148" y="504.5" width="237" height="24" rx="6" fill="#33261B"/><text x="156" y="521.0" font-size="13" fill="#FBF7EF">Leader’s best spot one road away</text></g></g>
<g class="sense"><rect x="0" y="533.2" width="148" height="11.5" fill="transparent"/><g class="tip"><path d="M136 539.0C280 539.0 280 278.8 425 278.8" fill="none" stroke="#E8542F" stroke-width="1.87" stroke-opacity="1"/><circle cx="136" cy="539.0" r="5.5" fill="#33261B"/><rect x="148" y="527.0" width="271" height="24" rx="6" fill="#33261B"/><text x="156" y="543.5" font-size="13" fill="#FBF7EF">Always on, the same in every position</text></g></g>
</svg>
<div class="hexkey"><span style="--c:#E8542F">Raises the score</span><span style="--c:#2CA7BA">Lowers it</span><span style="--c:#F5A81C">Evolved node</span></div>
<figcaption>All 49 connections of bot 196, drawn from its file. Thicker lines are stronger. Each dot on the left is one sense: point at it to see what it is and where it leads. Hollow dots are senses it doesn’t use. Colours show each line’s own effect; a line into an evolved node can be reversed by the next one.</figcaption>
</figure>

Its strongest direct links are easy to read: its own production counts for a move, and the leader’s production counts against it. One of the four senses it ignores is its own number of points.

### One generation

1. A population of networks, 150 in most runs, plays the same boards against the same opponents, including past champions.
2. Each gets a fitness score. The best of each species become parents.
3. The generation’s best network, its champion, is tested on new games it wasn’t selected on.
4. Everything is saved, so a run can stop and continue exactly where it was.

## The thirteen runs

The runs took place between 19 August and 4 September 2026. Each line says what was new.

| Run | Generations | Games | Hours |
| --- | ---: | ---: | ---: |
| **1.** First full run, unlimited trade offers | 406 | 1.0M | 13.5 |
| **2.** At most three offers per turn | 192 | 0.5M | 1.8 |
| **3.** Winning earns a bonus of 1 | 85 | 0.1M | 0.4 |
| **4.** Population of 150 | 953 | 2.4M | 6.0 |
| **5.** Win bonus of 3 | 2,069 | 5.2M | 12.6 |
| **6.** Win bonus of 2 | 1,423 | 3.6M | 8.1 |
| **7.** Fixed payoff per finishing place | 493 | 2.4M | 6.2 |
| **8.** Selection rebuilt | 2,505 | 20.3M | 35.3 |
| **9.** Finalists judged while looking ahead | 1,674 | 16.7M | 29.2 |
| **10.** 38 senses | 322 | 8.2M | 28.2 |
| **11.** 78 senses | 32 | 0.7M | 4.7 |
| **12.** 93 senses | 2,557 | 50.4M | 177.1 |
| **13.** An archive of playing styles | 100 | 5.7M | 23.1 |

Together that is 117,152,706 games and 346 hours of computing, just over 14 days, on an Apple M1 laptop. The games we played to compare finished bots come on top.

<figure>
<svg viewBox="0 0 460 280" role="img" aria-label="Average finishing place against the house bot over the generations of runs 4, 6, 8 and 12. Run 4 stays behind the house bot. Run 6 hovers around level. Run 8 settles about one place ahead. Run 12 settles about 1.2 places ahead.">
<line x1="64" x2="450" y1="229.1" y2="229.1" stroke="#DDD2BD"/><text x="56" y="233.1" font-size="13" text-anchor="end" fill="#6B5B4C">1 behind</text>
<line x1="64" x2="450" y1="145.6" y2="145.6" stroke="#6B5B4C" stroke-dasharray="5 4"/><text x="56" y="149.6" font-size="13" text-anchor="end" fill="#6B5B4C">level</text>
<line x1="64" x2="450" y1="62.1" y2="62.1" stroke="#DDD2BD"/><text x="56" y="66.1" font-size="13" text-anchor="end" fill="#6B5B4C">1 ahead</text>
<text x="64.0" y="270" font-size="13" text-anchor="start" fill="#6B5B4C">0</text>
<text x="139.4" y="270" font-size="13" text-anchor="middle" fill="#6B5B4C">500</text>
<text x="214.8" y="270" font-size="13" text-anchor="middle" fill="#6B5B4C">1,000</text>
<text x="290.2" y="270" font-size="13" text-anchor="middle" fill="#6B5B4C">1,500</text>
<text x="365.6" y="270" font-size="13" text-anchor="middle" fill="#6B5B4C">2,000</text>
<text x="441.0" y="270" font-size="13" text-anchor="middle" fill="#6B5B4C">2,500</text>
<polyline points="65.9,237.0 69.7,204.8 73.4,179.1 77.2,179.1 81.0,171.6 84.7,167.1 88.5,179.7 92.3,179.6 96.0,149.1 99.8,180.9 103.6,172.5 107.3,153.3 111.1,151.8 114.9,171.7 118.7,158.9 122.4,159.8 126.2,174.4 130.0,144.6 133.7,166.4 137.5,189.9 141.3,163.4 145.0,171.3 148.8,135.8 152.6,158.4 156.4,173.9 160.1,150.7 163.9,144.8 167.7,146.9 171.4,153.8 175.2,164.4 179.0,158.8 182.7,160.4 186.5,178.7 190.3,162.1 194.0,163.4 197.8,163.8 201.6,168.3 205.4,146.2" fill="none" stroke="#B9A98F" stroke-width="2" stroke-linejoin="round"/>
<polyline points="65.9,244.4 69.7,223.4 73.4,213.4 77.2,179.9 81.0,185.5 84.7,191.3 88.5,165.0 92.3,161.2 96.0,172.4 99.8,149.7 103.6,146.5 107.3,148.3 111.1,161.8 114.9,159.9 118.7,143.9 122.4,153.5 126.2,119.0 130.0,125.0 133.7,110.6 137.5,133.8 141.3,135.7 145.0,116.5 148.8,151.0 152.6,147.4 156.4,145.4 160.1,142.3 163.9,140.7 167.7,124.2 171.4,135.0 175.2,125.9 179.0,143.3 182.7,150.1 186.5,136.7 190.3,150.8 194.0,163.6 197.8,152.4 201.6,141.0 205.4,139.4 209.1,153.5 212.9,144.0 216.7,133.5 220.4,154.5 224.2,156.6 228.0,137.9 231.7,110.4 235.5,129.4 239.3,144.3 243.1,140.8 246.8,111.4 250.6,148.3 254.4,161.4 258.1,156.2 261.9,151.8 265.7,144.4 269.4,129.3 273.2,156.1 276.8,145.4" fill="none" stroke="#6B5B4C" stroke-width="2" stroke-linejoin="round"/>
<polyline points="65.9,206.0 69.7,168.2 73.4,155.8 77.2,154.6 81.0,154.1 84.7,166.3 88.5,164.0 92.3,159.2 96.0,166.0 99.8,167.7 103.6,164.2 107.3,160.8 111.1,147.4 114.9,150.3 118.7,172.9 122.4,165.0 126.2,109.0 130.0,103.2 133.7,111.1 137.5,118.2 141.3,119.3 145.0,105.4 148.8,82.6 152.6,104.4 156.4,124.1 160.1,104.3 163.9,86.4 167.7,77.9 171.4,76.9 175.2,59.7 179.0,60.0 182.7,59.9 186.5,57.1 190.3,58.2 194.0,57.3 197.8,58.4 201.6,61.0 205.4,57.9 209.1,59.2 212.9,58.0 216.7,57.9 220.4,57.1 224.2,60.9 228.0,61.0 231.7,57.8 235.5,60.7 239.3,57.1 243.1,58.5 246.8,62.8 250.6,64.6 254.4,66.3 258.1,60.8 261.9,63.7 265.7,62.8 269.4,61.6 273.2,64.7 277.0,61.9 280.7,62.9 284.5,62.6 288.3,61.9 292.1,61.5 295.8,62.5 299.6,57.7 303.4,62.3 307.1,56.2 310.9,58.0 314.7,59.5 318.4,60.7 322.2,63.1 326.0,60.9 329.8,59.6 333.5,63.6 337.3,60.6 341.1,65.5 344.8,58.4 348.6,58.4 352.4,63.4 356.1,56.4 359.9,61.0 363.7,59.4 367.4,63.1 371.2,58.3 375.0,58.9 378.8,61.7 382.5,57.4 386.3,56.8 390.1,57.0 393.8,60.9 397.6,56.3 401.4,56.4 405.1,62.2 408.9,59.3 412.7,61.0 416.5,56.7 420.2,61.9 424.0,63.4 427.8,66.2 431.5,66.3 435.3,66.1 439.1,66.6" fill="none" stroke="#2CA7BA" stroke-width="2" stroke-linejoin="round"/>
<polyline points="65.9,182.7 69.7,126.8 73.4,123.7 77.2,109.4 81.0,114.0 84.7,114.3 88.5,87.4 92.3,74.0 96.0,88.3 99.8,74.7 103.6,75.2 107.3,77.2 111.1,80.3 114.9,88.8 118.7,78.6 122.4,53.7 126.2,41.3 130.0,63.3 133.7,72.7 137.5,63.5 141.3,67.9 145.0,68.0 148.8,64.4 152.6,50.1 156.4,47.9 160.1,49.8 163.9,49.4 167.7,49.4 171.4,49.5 175.2,50.0 179.0,48.0 182.7,48.7 186.5,47.3 190.3,50.8 194.0,49.8 197.8,50.2 201.6,39.6 205.4,43.5 209.1,43.1 212.9,31.2 216.7,26.3 220.4,25.7 224.2,27.7 228.0,31.4 231.7,28.8 235.5,36.1 239.3,39.3 243.1,39.6 246.8,42.8 250.6,49.7 254.4,43.1 258.1,44.6 261.9,42.1 265.7,42.3 269.4,41.6 273.2,45.9 277.0,43.4 280.7,45.3 284.5,45.8 288.3,47.5 292.1,46.7 295.8,46.4 299.6,43.5 303.4,46.3 307.1,43.9 310.9,44.3 314.7,46.1 318.4,44.4 322.2,43.0 326.0,46.4 329.8,44.8 333.5,42.3 337.3,42.1 341.1,45.3 344.8,44.5 348.6,46.0 352.4,44.6 356.1,41.3 359.9,41.0 363.7,38.4 367.4,39.3 371.2,41.9 375.0,42.0 378.8,39.6 382.5,40.0 386.3,40.8 390.1,34.2 393.8,36.3 397.6,32.4 401.4,33.2 405.1,34.9 408.9,37.3 412.7,39.3 416.5,42.1 420.2,37.2 424.0,41.2 427.8,43.8 431.5,46.0 435.3,45.7 439.1,43.6 442.8,42.3 446.6,46.7" fill="none" stroke="#E8542F" stroke-width="2" stroke-linejoin="round"/>
</svg>
<div class="hexkey"><span style="--c:#B9A98F">Run 4</span><span style="--c:#6B5B4C">Run 6</span><span style="--c:#2CA7BA">Run 8</span><span style="--c:#E8542F">Run 12</span></div>
<figcaption>How far each generation’s champion finished ahead of the house bot, in places, averaged over 25 generations. Higher is better; two bots of each kind share a table, so 2 is the maximum. Champions of run 12 were tested while looking a move ahead and the others were not, so its line isn’t directly comparable.</figcaption>
</figure>

## Chapter 1: the scoreboard was wrong

Run 1 looked like a triumph. Its rating put the champions far above the house bot from start to finish. Then we sat one down against the house bot directly, and it lost: it won 44.7% of games where 50% would be even.

There were two problems.

**The rating measured the wrong thing.** Two out of three test games had no house bot at the table. The rating mostly said that a champion beat its random siblings, which every champion does.

**The bots never stopped trading.** An offer cost nothing in training, so they made hundreds per game. At a real table every offer interrupts three people.

We changed both. From then on, the headline number was a direct match against the house bot: two seats each, the same board played in all six seatings, with a confidence interval. And a bot could make at most three offers per turn. That also made training two to three times faster.

Run 2 then produced **bot 162**, the first to beat the house bot on both measures: 0.31 places ahead, and 52.5% of games won.

## Chapter 2: what should count as good?

At first, fitness was the average finishing place. That treats moving from fourth to third as being worth as much as moving from second to first. One champion of run 2 showed the risk: it finished higher than the house bot on average, yet won *fewer* games.

So we added a bonus for winning, and tried three sizes.

| Win bonus | Best bot | Ahead by | Wins |
| ---: | ---: | ---: | ---: |
| 1 | 378 | 0.63 | 73.3% |
| 3 | 1849 | 0.78 | 77.7% |
| 2 | 462 | 0.83 | 73.0% |

Runs 4, 5 and 6, in the order we ran them. “Ahead by” is in places; both results are against the house bot.

A bonus of 3 improved quickly, then went nowhere for more than a thousand generations while its networks swelled to over 300 connections. A bonus of 2 did better where it counted: its first released bot, 426, beat 1849 in 55.8% of games, and bot 462 then beat 426 in 61.3%. We kept 2 from there on. Run 7’s alternative, a fixed payoff for each place, never caught up.

That comparison also taught us that the house bot was wearing out as a measuring stick. Against it, 426 and 1849 looked like equals. Against each other, they weren’t.

## Chapter 3: selection had become a lottery

After generation 462, run 6 went nearly a thousand generations without producing a better bot we could confirm. The arithmetic explained why. Each network was judged on about 16 games. With 150 candidates, that only reliably separates networks more than about 1.4 places apart. Bot 462’s celebrated improvement had been 0.28. We were mostly picking the luckiest network, not the best.

Run 8 got five changes at once:

- **Everyone plays every chair.** The same deal is played once from each seat, so luck with the board and seat cancels out.
- **Knockout rounds.** Everyone plays a few games, then the better half plays more, and so on. Finalists end up with around 124 games instead of 16.
- **Points margin instead of place.** How far you win or lose by says more than whether you came second or third.
- **Tougher sparring.** Past champions that still win get picked as opponents more often.
- **The house bot leaves training.** It became purely a measuring stick, so that nobody could train for the test.

**Bot 723** beat 462 in 68.6% of games, a bigger lead than any new bot had taken over the one before it. Because we changed five things together, we can’t say which mattered most.

## Chapter 4: rock, paper, scissors

While checking run 8’s old champions we found an odd one. Generation 642 beat the newer 723 clearly, by 0.45 places, but did poorly against the house bot. It hadn’t become a better player. It had found a way to beat its relatives.

So a newer bot isn’t automatically a stronger one, and a single match can’t crown a champion. Every candidate since then has faced **four tests**:

1. Head to head against the current best.
2. Against the house bot, two against two.
3. Alone against three house bots.
4. Against generation 642, the specialist.

Bot 1526 was the first to be put through all four. We also put 642 into the training games as a permanent sparring partner, so that its trick would have to be answered.

## Chapter 5: one move further

Until then, a bot judged each move by the position right after it. A trade was worth the cards it brought, not the settlement those cards would pay for.

On 23 August we let the finished networks look one move further: take the eight most promising moves, then check the best follow-up to each. With **the same network and no extra training**:

- it beat its old self in 54.7% of games,
- its share of wins alone against three house bots rose from 55.5% to 64.8%,
- and its match against specialist 642 turned from a loss into a win.

It takes less than a thousandth of a second per decision. From run 9 on, we also judged the finalists of each generation this way, so that they were bred for how they would actually play.

Run 9 then stalled for 450 generations. An older bot in its training games was using up opponent slots without teaching anything new. We removed it and raised the minimum number of games, and the run eventually produced **bot 1369**.

Three later additions to the search gained less. Looking ahead when answering a trade made no difference we could measure. For two others we only have brief notes: planning the opening by playing it out was worth about 2% more wins, and weighing the dice before rolling made no difference.

## Chapter 6: roads to nowhere

The next idea came from playing against the bots. They picked good starting spots and managed their cards well, but built roads that led nowhere.

The reason was simple: they couldn’t see where a road was going. Nothing in their 32 senses told a road towards a rich open spot from one into a dead end. We added more senses in three steps:

| What was new | Run | Senses |
| --- | ---: | ---: |
| The best open spots within reach, for me and for the leader | 10 | 38 |
| All three opponents, contested spots, what the robber costs each player, trade rates, my own cards | 11 | 78 |
| An estimate of every opponent’s hand, counted from the cards everyone saw move | 12 | 93 |

The card counting uses only public information. In 100 test games it was off by 0.28 cards per resource on average, against 0.94 for simply spreading a hand evenly.

Run 10 produced **bot 196**, which won 74.4% of its games alone against three house bots, a record. We almost missed it. It sat in the archive for two days while we tested newer, weaker champions. Since then we check every distinct champion a run leaves behind.

## Chapter 7: the long run

Run 12 is where most of the computing went: 50 million games over eight days. For the first several hundred generations it looked like a mistake. Its champions beat other networks but were clearly worse than 196 against house bots.

Then **bot 987** became the first to beat the champion before it on all four tests. When progress slowed again, we found that the run’s sparring partners had become too easy. We swapped in 987 and 921, and 42 generations later came **bot 1159**, which beat 987 in 57–58% of games.

After that it got hard. One champion held on for more than 340 generations. We tried three remedies from the research literature:

- **Shrinking the networks.** All our mutations added parts and none removed them. A phase of deleting connections left the average size unchanged, though it did dislodge a long-standing champion.
- **Age groups.** New networks compete only with others of a similar age, so that they aren’t crushed at birth. Early versions kept wiping out much of the population, and once we had to go back to a saved copy. The corrected version produced bots 1798 and 1905.
- **An archive of styles.** Run 13 keeps the best network for each of 144 ways of playing, by how much it produces and whether it prefers cities or roads. It filled 128 of them. We stopped it after 100 generations, and nothing from it has been released.

For this post we tested run 13’s final champion. Alone against three house bots it won 72%, but it lost to 1798, winning 45% of their games (interval 42–48%). That isn’t a verdict on the idea: this file is the best of its last generation, not necessarily the best in the archive.

## How they compare today

The numbers above were measured at different times, under slightly different rules and search settings. For this post we therefore gave all 14 released bots the same test, playing the way they play on the site.

<figure>
<div class="span" style="--c:#2CA7BA"><span>Bot 162<small>Run 2</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:20.3%;width:6.2%"></i><i class="at" style="left:23.4%"></i></span><b>23%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 378<small>Run 4</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:44.7%;width:7.1%"></i><i class="at" style="left:48.2%"></i></span><b>48%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 1849<small>Run 5</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:44.7%;width:7.1%"></i><i class="at" style="left:48.2%"></i></span><b>48%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 426<small>Run 6</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:54.9%;width:7.5%"></i><i class="at" style="left:58.6%"></i></span><b>59%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 462<small>Run 6</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:42.6%;width:7.3%"></i><i class="at" style="left:46.2%"></i></span><b>46%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 723<small>Run 8</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:66.1%;width:6.3%"></i><i class="at" style="left:69.2%"></i></span><b>69%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 1526<small>Run 8</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:61.9%;width:6.4%"></i><i class="at" style="left:65.1%"></i></span><b>65%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 1369<small>Run 9</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:61.8%;width:7.4%"></i><i class="at" style="left:65.5%"></i></span><b>66%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 196<small>Run 10</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:69.6%;width:6.8%"></i><i class="at" style="left:73.0%"></i></span><b>73%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 921<small>Run 12</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:59.8%;width:6.4%"></i><i class="at" style="left:63.0%"></i></span><b>63%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 987<small>Run 12</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:71.2%;width:6.8%"></i><i class="at" style="left:74.6%"></i></span><b>75%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 1159<small>Run 12</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:71.7%;width:6.3%"></i><i class="at" style="left:74.9%"></i></span><b>75%</b></div>
<div class="span" style="--c:#E8542F"><span>Bot 1798<small>Run 12</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:63.1%;width:7.0%"></i><i class="at" style="left:66.6%"></i></span><b>67%</b></div>
<div class="span" style="--c:#2CA7BA"><span>Bot 1905<small>Run 12</small></span><span class="on"><i class="even" style="left:25%"></i><i class="from" style="left:72.0%;width:6.3%"></i><i class="at" style="left:75.1%"></i></span><b>75%</b></div>
<figcaption>Share of games won alone against three house bots, with 95% intervals. Each bot played 800 games on the same 200 boards, once from every chair. In order of release. The scale runs from 0 to 100% and the dashed line marks 25%, an even share. Bot 1798, in orange, is our default.</figcaption>
</figure>

Most of the gain came within three days of the first network run: bot 723 was released on 22 August. The four highest, 196, 987, 1159 and 1905, can’t be told apart on this test. The networks remain small: bot 196 has 49 connections and bot 1798 has 176.

## Why bot 1798 is the default

*Update, January 2027: our default is now [a bot that plans its whole turn](/blog/a-bot-that-plans-its-turn). Before that, bot 1798 had learned to choose its opening by [how soon it can reach 10 points](/blog/jev-race). That took it from 70.5% to 81.8% of games alone against three house bots, and it beats its old self in 53.6%. Both versions of 1798 can still be picked at the table.*

On 2 September we made 1905 the default, because it beat 1159 head to head and held its own on the other tests. A day later we took that back. We had only compared it with the bot in the chair. Bot 1798, already released, had never played it.

When they met, 1798 won: 52.4% and 52.9% of games on two separate sets of boards. It also beats 1159, with 57.9% and 59.1%. Its weak spot is the test in the chart, where 1905 wins 75% and 1798 only 67%.

So 1905 is better at punishing weak opponents, and 1798 is better against strong ones. We chose 1798 because we think a person is closer to a strong opponent. That is a judgement, not a measurement.

## What we’d tell someone starting out

- **Fix the measuring first.** Our training took off when we could finally tell good networks from lucky ones.
- **Test against the opponent you make claims about.** Beating your own relatives proves little.
- **Look at what the bot can see.** If it keeps making the same mistake, it may be missing information rather than skill.
- **Play against it.** People noticed the endless offers and the pointless roads. No number did.
- **Expect to be fooled by the newest result.** Keep everything, and compare with all of it.

## What this record can’t tell you

We wrote this from the saved training logs, the saved networks and our notes from the time. There are gaps and weak points:

- **The first stage left no logs.** For the runs that evolved the house bot’s weights we only have our notes.
- **Early champions are incomplete.** Only from run 6 on did we save every champion.
- **Match results survive as summaries.** We didn’t keep the raw output. We replayed one, 1798 against 1905, and it came out identical to the last digit.
- **Most changes weren’t tested in isolation.** Runs differed in several ways and each ran once, so our explanations of why one did better are informed guesses.
- **One of our own claims didn’t hold up.** Our notes say the new senses let run 10 catch up with the house bot after 8 generations, where run 9 needed 66. But run 9’s champions were then tested without looking ahead. When we switched its test at generation 85, its score jumped by more than a full place. The comparison says little about the senses. Nor do the logs show that starting run 12 with most senses switched off helped: like run 11, it first got ahead in generation 22.
- **We never measured the bots against people.** Everything here is bots against bots.

## Recommendations for future research

- **Test the bots against people.** It’s the question behind our choice of default, and the one we can’t answer yet.
- **Finish the style archive.** Run the four tests on every network in run 13’s archive, not only on its last champion.
- **Change one thing at a time.** Repeat run 8 with each of its five changes removed in turn, and run each version several times.
- **Test what the senses are worth.** Blank out the card counting in a finished bot and see how much weaker it gets.
- **Play a full tournament.** Let every released bot meet every other, to map who beats whom instead of looking for one winner.
- **Learn from every decision.** Use reinforcement learning to refine an evolved network. That would show how much evolution leaves on the table.
- **Learn from other kinds of players.** Two general decision models recently [won more than an even share](/blog/jev-and-luna) against bot 1798 without any training for this game. Their games could be useful sparring.
