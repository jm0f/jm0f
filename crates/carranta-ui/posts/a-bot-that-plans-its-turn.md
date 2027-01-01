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

<figure>
<svg viewBox="0 0 362 296" style="max-width:500px;margin:0 auto" role="img" aria-label="Three lines the planner compared in one turn, with its score after each move. Buying a card scores 3.2 and stops. Trading four wood for an ore scores 2.0, then a road 3.3, then a card 5.8. Trading four wood for a brick scores only 0.6, then a road 1.4, then a settlement 8.4, the best. It plays that trade.">
<text x="0" y="13" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">In hand: 8 wood, 2 wheat, 1 brick, 1 wool, 1 ore</text>
<text x="72" y="42" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">First move</text>
<text x="190" y="42" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">Second</text>
<text x="308" y="42" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">Third</text>
<path d="M6 24V161M6 83H20M6 161H20" fill="none" stroke="#B9A98F" stroke-width="2"/>
<path d="M6 161V239H20" fill="none" stroke="#E8542F" stroke-width="3"/>
<rect x="20" y="52" width="104" height="62" rx="7" fill="#FBF7EF" stroke="#B9A98F" stroke-width="1.5"/>
<text x="72" y="70" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">Buy a</text>
<text x="72" y="85" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">card</text>
<text x="72" y="105" font-size="14" font-weight="700" text-anchor="middle" fill="#33261B">+3.2</text>
<rect x="20" y="130" width="104" height="62" rx="7" fill="#FBF7EF" stroke="#B9A98F" stroke-width="1.5"/>
<text x="72" y="148" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">4 wood</text>
<text x="72" y="163" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">for an ore</text>
<text x="72" y="183" font-size="14" font-weight="400" text-anchor="middle" fill="#33261B">+2.0</text>
<line x1="124" x2="138" y1="161" y2="161" stroke="#B9A98F" stroke-width="2"/>
<rect x="138" y="130" width="104" height="62" rx="7" fill="#FBF7EF" stroke="#B9A98F" stroke-width="1.5"/>
<text x="190" y="148" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">Build</text>
<text x="190" y="163" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">a road</text>
<text x="190" y="183" font-size="14" font-weight="400" text-anchor="middle" fill="#33261B">+3.3</text>
<line x1="242" x2="256" y1="161" y2="161" stroke="#B9A98F" stroke-width="2"/>
<rect x="256" y="130" width="104" height="62" rx="7" fill="#FBF7EF" stroke="#B9A98F" stroke-width="1.5"/>
<text x="308" y="148" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">Buy a</text>
<text x="308" y="163" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">card</text>
<text x="308" y="183" font-size="14" font-weight="700" text-anchor="middle" fill="#33261B">+5.8</text>
<rect x="20" y="208" width="104" height="62" rx="7" fill="#E8542F" stroke="#E8542F" stroke-width="2"/>
<text x="72" y="226" font-size="13" font-weight="600" text-anchor="middle" fill="#FFFFFF">4 wood</text>
<text x="72" y="241" font-size="13" font-weight="600" text-anchor="middle" fill="#FFFFFF">for a brick</text>
<text x="72" y="261" font-size="14" font-weight="700" text-anchor="middle" fill="#FFFFFF">+0.6</text>
<line x1="124" x2="138" y1="239" y2="239" stroke="#E8542F" stroke-width="3"/>
<rect x="138" y="208" width="104" height="62" rx="7" fill="#FBF7EF" stroke="#E8542F" stroke-width="2"/>
<text x="190" y="226" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">Build</text>
<text x="190" y="241" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">a road</text>
<text x="190" y="261" font-size="14" font-weight="400" text-anchor="middle" fill="#33261B">+1.4</text>
<line x1="242" x2="256" y1="239" y2="239" stroke="#E8542F" stroke-width="3"/>
<rect x="256" y="208" width="104" height="62" rx="7" fill="#FBF7EF" stroke="#E8542F" stroke-width="2"/>
<text x="308" y="226" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">Build a</text>
<text x="308" y="241" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">settlement</text>
<text x="308" y="261" font-size="14" font-weight="700" text-anchor="middle" fill="#33261B">+8.4</text>
<text x="138" y="78" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">It can’t know which card</text>
<text x="138" y="95" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">it would draw, so it stops.</text>
<text x="20" y="290" font-size="13" font-weight="600" text-anchor="start" fill="#33261B">Played. Then it thinks again.</text>
</svg>
<figcaption>A real turn from a game between planners, with three of the lines it compared. Each number is how much better the network likes the position than ending the turn at once, on its own scale, not in game points. On its own, the trade for a brick was only the fourth-best first move.</figcaption>
</figure>

Some moves need more care:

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

<figure>
<svg viewBox="0 0 362 306" style="max-width:500px;margin:0 auto" role="img" aria-label="Six plans for one turn, each played on 12 times. The network’s favourite, trading for ore, then a road and a settlement, averaged 56%. Its fourth choice, a road, then trading for ore and building a city, averaged 72%, 13 points above the average of the six. The other four averaged between 52% and 60%.">
<text x="0" y="14" font-size="14" font-weight="600" text-anchor="start" fill="#33261B">1. List plans</text>
<text x="208" y="14" font-size="14" font-weight="600" text-anchor="middle" fill="#33261B">2. Play each on</text>
<text x="362" y="14" font-size="14" font-weight="600" text-anchor="end" fill="#33261B">3. Learn</text>
<line x1="223.6" x2="223.6" y1="30" y2="286" stroke="#6B5B4C" stroke-width="1.5" stroke-dasharray="5 4"/>
<text x="0" y="51" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Get ore, road,</text><text x="0" y="66" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">settlement</text>
<line x1="122.0" x2="294.0" y1="54" y2="54" stroke="#DDD2BD"/>
<g fill="#2CA7BA" opacity=".4"><circle cx="225.2" cy="54" r="4"/><circle cx="266.5" cy="54" r="4"/><circle cx="242.4" cy="54" r="4"/><circle cx="237.2" cy="54" r="4"/><circle cx="208.0" cy="54" r="4"/><circle cx="166.7" cy="54" r="4"/><circle cx="196.0" cy="54" r="4"/><circle cx="199.4" cy="54" r="4"/><circle cx="170.2" cy="54" r="4"/><circle cx="249.3" cy="54" r="4"/><circle cx="204.6" cy="54" r="4"/><circle cx="252.7" cy="54" r="4"/></g>
<circle cx="218.1" cy="54" r="7" fill="#2CA7BA" stroke="#FBF7EF" stroke-width="1.5"/>
<text x="362" y="59" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">−3</text>
<text x="0" y="93" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Get wool, road,</text><text x="0" y="108" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">settlement</text>
<line x1="122.0" x2="294.0" y1="96" y2="96" stroke="#DDD2BD"/>
<g fill="#2CA7BA" opacity=".4"><circle cx="194.2" cy="96" r="4"/><circle cx="245.8" cy="96" r="4"/><circle cx="194.2" cy="96" r="4"/><circle cx="263.0" cy="96" r="4"/><circle cx="214.9" cy="96" r="4"/><circle cx="178.8" cy="96" r="4"/><circle cx="209.7" cy="96" r="4"/><circle cx="233.8" cy="96" r="4"/><circle cx="192.5" cy="96" r="4"/><circle cx="247.6" cy="96" r="4"/><circle cx="239.0" cy="96" r="4"/><circle cx="211.4" cy="96" r="4"/></g>
<circle cx="218.7" cy="96" r="7" fill="#2CA7BA" stroke="#FBF7EF" stroke-width="1.5"/>
<text x="362" y="101" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">−3</text>
<text x="0" y="135" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Get brick, road,</text><text x="0" y="150" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">settlement</text>
<line x1="122.0" x2="294.0" y1="138" y2="138" stroke="#DDD2BD"/>
<g fill="#2CA7BA" opacity=".4"><circle cx="196.0" cy="138" r="4"/><circle cx="275.1" cy="138" r="4"/><circle cx="237.2" cy="138" r="4"/><circle cx="256.2" cy="138" r="4"/><circle cx="214.9" cy="138" r="4"/><circle cx="233.8" cy="138" r="4"/><circle cx="206.3" cy="138" r="4"/><circle cx="214.9" cy="138" r="4"/><circle cx="156.4" cy="138" r="4"/><circle cx="213.2" cy="138" r="4"/><circle cx="214.9" cy="138" r="4"/><circle cx="244.1" cy="138" r="4"/></g>
<circle cx="221.6" cy="138" r="7" fill="#2CA7BA" stroke="#FBF7EF" stroke-width="1.5"/>
<text x="362" y="143" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">−1</text>
<text x="0" y="177" font-size="13" font-weight="600" text-anchor="start" fill="#33261B">Road, get ore,</text><text x="0" y="192" font-size="13" font-weight="600" text-anchor="start" fill="#33261B">city</text>
<line x1="122.0" x2="294.0" y1="180" y2="180" stroke="#DDD2BD"/>
<g fill="#E8542F" opacity=".4"><circle cx="232.1" cy="180" r="4"/><circle cx="230.4" cy="180" r="4"/><circle cx="239.0" cy="180" r="4"/><circle cx="245.8" cy="180" r="4"/><circle cx="294.0" cy="180" r="4"/><circle cx="237.2" cy="180" r="4"/><circle cx="194.2" cy="180" r="4"/><circle cx="251.0" cy="180" r="4"/><circle cx="294.0" cy="180" r="4"/><circle cx="294.0" cy="180" r="4"/><circle cx="264.8" cy="180" r="4"/><circle cx="177.0" cy="180" r="4"/></g>
<circle cx="246.0" cy="180" r="7" fill="#E8542F" stroke="#FBF7EF" stroke-width="1.5"/>
<text x="362" y="185" font-size="14" font-weight="700" text-anchor="end" fill="#33261B">+13</text>
<text x="0" y="219" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Get ore, road,</text><text x="0" y="234" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">other settlement</text>
<line x1="122.0" x2="294.0" y1="222" y2="222" stroke="#DDD2BD"/>
<g fill="#2CA7BA" opacity=".4"><circle cx="220.0" cy="222" r="4"/><circle cx="228.6" cy="222" r="4"/><circle cx="204.6" cy="222" r="4"/><circle cx="247.6" cy="222" r="4"/><circle cx="122.0" cy="222" r="4"/><circle cx="216.6" cy="222" r="4"/><circle cx="214.9" cy="222" r="4"/><circle cx="216.6" cy="222" r="4"/><circle cx="192.5" cy="222" r="4"/><circle cx="239.0" cy="222" r="4"/><circle cx="226.9" cy="222" r="4"/><circle cx="209.7" cy="222" r="4"/></g>
<circle cx="211.8" cy="222" r="7" fill="#2CA7BA" stroke="#FBF7EF" stroke-width="1.5"/>
<text x="362" y="227" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">−7</text>
<text x="0" y="261" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Get wool, road,</text><text x="0" y="276" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">other settlement</text>
<line x1="122.0" x2="294.0" y1="264" y2="264" stroke="#DDD2BD"/>
<g fill="#2CA7BA" opacity=".4"><circle cx="180.5" cy="264" r="4"/><circle cx="237.2" cy="264" r="4"/><circle cx="233.8" cy="264" r="4"/><circle cx="254.4" cy="264" r="4"/><circle cx="294.0" cy="264" r="4"/><circle cx="204.6" cy="264" r="4"/><circle cx="197.7" cy="264" r="4"/><circle cx="213.2" cy="264" r="4"/><circle cx="196.0" cy="264" r="4"/><circle cx="232.1" cy="264" r="4"/><circle cx="245.8" cy="264" r="4"/><circle cx="221.8" cy="264" r="4"/></g>
<circle cx="225.5" cy="264" r="7" fill="#2CA7BA" stroke="#FBF7EF" stroke-width="1.5"/>
<text x="362" y="269" font-size="14" font-weight="400" text-anchor="end" fill="#33261B">+1</text>
<text x="122" y="302" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">0%</text><text x="208" y="302" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">chance of winning</text><text x="294" y="302" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">100%</text>
</svg>
<figcaption>One real turn, treated as in training. The plans are in the network’s own order, best first, and “get” means trading wheat for it. Each small dot is one play-out and each large dot their average. The dashed line is the average of all six plans, and the last column is how far above or below it each one came. Here the fourth choice did best, and that’s the kind of mistake the training corrects.</figcaption>
</figure>

Those prediction networks were useful after all: they scored the positions where the play-outs stopped.

Keeping bot 1798’s network at its small size gained nothing, so we built onto it. We added 64 new neurons, each reading everything the bot can sense, and trained old and new together. That took it from 176 connections to 6,264:

<figure>
<svg viewBox="-1 0 364 230" style="max-width:500px;margin:0 auto" role="img" aria-label="The planner’s network. 93 inputs lead to two parts side by side: bot 1798’s network with 176 connections, and 64 new neurons with 6,080 connections. Both lead to one score.">
<path d="M84 104C102 104 96 44 114 44M262 44C280 44 272 104 290 104" fill="none" stroke="#B9A98F" stroke-width="2"/>
<path d="M84 104C102 104 96 160 114 160M262 160C280 160 272 104 290 104" fill="none" stroke="#E8542F" stroke-width="6"/>
<rect x="0" y="62" width="84" height="84" rx="7" fill="#FBF7EF" stroke="#B9A98F" stroke-width="1.5"/><text x="42" y="92" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">What it</text><text x="42" y="108" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">senses</text><text x="42" y="128" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">93 inputs</text>
<rect x="114" y="8" width="148" height="72" rx="7" fill="#FBF7EF" stroke="#B9A98F" stroke-width="1.5"/><text x="188" y="38" font-size="13" font-weight="600" text-anchor="middle" fill="#33261B">Bot 1798’s network</text><text x="188" y="58" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">176 connections</text>
<rect x="114" y="96" width="148" height="128" rx="7" fill="#FBF7EF" stroke="#E8542F" stroke-width="2"/><text x="188" y="118" font-size="13" font-weight="600" text-anchor="middle" fill="#33261B">64 new neurons</text><text x="188" y="136" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">6,080 connections</text>
<g fill="#E8542F"><circle cx="128" cy="158" r="2.8"/><circle cx="136" cy="158" r="2.8"/><circle cx="144" cy="158" r="2.8"/><circle cx="152" cy="158" r="2.8"/><circle cx="160" cy="158" r="2.8"/><circle cx="168" cy="158" r="2.8"/><circle cx="176" cy="158" r="2.8"/><circle cx="184" cy="158" r="2.8"/><circle cx="192" cy="158" r="2.8"/><circle cx="200" cy="158" r="2.8"/><circle cx="208" cy="158" r="2.8"/><circle cx="216" cy="158" r="2.8"/><circle cx="224" cy="158" r="2.8"/><circle cx="232" cy="158" r="2.8"/><circle cx="240" cy="158" r="2.8"/><circle cx="248" cy="158" r="2.8"/><circle cx="128" cy="172" r="2.8"/><circle cx="136" cy="172" r="2.8"/><circle cx="144" cy="172" r="2.8"/><circle cx="152" cy="172" r="2.8"/><circle cx="160" cy="172" r="2.8"/><circle cx="168" cy="172" r="2.8"/><circle cx="176" cy="172" r="2.8"/><circle cx="184" cy="172" r="2.8"/><circle cx="192" cy="172" r="2.8"/><circle cx="200" cy="172" r="2.8"/><circle cx="208" cy="172" r="2.8"/><circle cx="216" cy="172" r="2.8"/><circle cx="224" cy="172" r="2.8"/><circle cx="232" cy="172" r="2.8"/><circle cx="240" cy="172" r="2.8"/><circle cx="248" cy="172" r="2.8"/><circle cx="128" cy="186" r="2.8"/><circle cx="136" cy="186" r="2.8"/><circle cx="144" cy="186" r="2.8"/><circle cx="152" cy="186" r="2.8"/><circle cx="160" cy="186" r="2.8"/><circle cx="168" cy="186" r="2.8"/><circle cx="176" cy="186" r="2.8"/><circle cx="184" cy="186" r="2.8"/><circle cx="192" cy="186" r="2.8"/><circle cx="200" cy="186" r="2.8"/><circle cx="208" cy="186" r="2.8"/><circle cx="216" cy="186" r="2.8"/><circle cx="224" cy="186" r="2.8"/><circle cx="232" cy="186" r="2.8"/><circle cx="240" cy="186" r="2.8"/><circle cx="248" cy="186" r="2.8"/><circle cx="128" cy="200" r="2.8"/><circle cx="136" cy="200" r="2.8"/><circle cx="144" cy="200" r="2.8"/><circle cx="152" cy="200" r="2.8"/><circle cx="160" cy="200" r="2.8"/><circle cx="168" cy="200" r="2.8"/><circle cx="176" cy="200" r="2.8"/><circle cx="184" cy="200" r="2.8"/><circle cx="192" cy="200" r="2.8"/><circle cx="200" cy="200" r="2.8"/><circle cx="208" cy="200" r="2.8"/><circle cx="216" cy="200" r="2.8"/><circle cx="224" cy="200" r="2.8"/><circle cx="232" cy="200" r="2.8"/><circle cx="240" cy="200" r="2.8"/><circle cx="248" cy="200" r="2.8"/></g>
<rect x="290" y="68" width="72" height="72" rx="7" fill="#FBF7EF" stroke="#B9A98F" stroke-width="1.5"/><text x="326" y="100" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">One</text><text x="326" y="116" font-size="13" font-weight="400" text-anchor="middle" fill="#33261B">score</text>
</svg>
<figcaption>The network that judges a plan. The new part sits beside the old one, and the two add up to one score. Eight more connections, not drawn, lead straight from inputs to the score.</figcaption>
</figure>

That is still tiny, and the planner usually takes a few thousandths of a second to choose a move.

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

That calculation had made bot 1798 stronger, so we gave it to the planner too. For each place it could settle, it estimates how many rounds every player is likely to need to reach ten points, and picks the one that puts it furthest ahead of its average opponent. It chooses the planner’s two settlements and two roads. After that, the planner plays as before.

<figure>
<svg viewBox="0 0 368 316" style="max-width:500px;margin:0 auto" role="img" aria-label="Two places for a first settlement, as races to ten points. The place the planner picks makes 10 cards in 36 rolls and reaches ten points in 14.4 rounds, 4.4 before the average opponent. The place that produces most makes 13 cards in 36 rolls and takes 16.1 rounds, 1.4 behind the average opponent.">
<text x="0" y="14" font-size="14" font-weight="600" text-anchor="start" fill="#33261B">The place it picks</text>
<text x="0" y="32" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">Brick, wheat and ore: 10 cards in 36 rolls</text>
<line x1="8.0" x2="261.4" y1="58" y2="58" stroke="#E8542F" stroke-width="3"/>
<circle cx="8.0" cy="58" r="4" fill="#E8542F"/>
<path d="M332.9 37H344.9L338.9 47Z" fill="#33261B"/>
<path d="M43.0 65V53L47.5 47L52.0 53V56H61.0V65Z" fill="#E8542F" stroke="#FBF7EF" stroke-width="1.5"/>
<path d="M78.2 65V53L82.7 47L87.2 53V56H96.2V65Z" fill="#E8542F" stroke="#FBF7EF" stroke-width="1.5"/>
<path d="M130.5 64V56L136.5 50L142.5 56V64Z" fill="#E8542F" stroke="#FBF7EF" stroke-width="1.5"/>
<path d="M150.4 65V53L154.9 47L159.4 53V56H168.4V65Z" fill="#E8542F" stroke="#FBF7EF" stroke-width="1.5"/>
<rect x="179.0" y="50" width="10" height="15" rx="2" fill="#FBF7EF" stroke="#E8542F" stroke-width="2"/>
<rect x="205.4" y="50" width="10" height="15" rx="2" fill="#FBF7EF" stroke="#E8542F" stroke-width="2"/>
<rect x="230.0" y="50" width="10" height="15" rx="2" fill="#FBF7EF" stroke="#E8542F" stroke-width="2"/>
<rect x="256.4" y="50" width="10" height="15" rx="2" fill="#FBF7EF" stroke="#E8542F" stroke-width="2"/>
<text x="0" y="91" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Ten points in <tspan font-weight="700">14.4</tspan> rounds, opponents in <tspan font-weight="700">18.8</tspan></text>
<text x="0" y="134" font-size="14" font-weight="600" text-anchor="start" fill="#33261B">The place that produces most</text>
<text x="0" y="152" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">Wheat, wheat and wool: 13 cards in 36 rolls</text>
<line x1="8.0" x2="291.4" y1="178" y2="178" stroke="#6B5B4C" stroke-width="3"/>
<circle cx="8.0" cy="178" r="4" fill="#6B5B4C"/>
<path d="M260.7 157H272.7L266.7 167Z" fill="#33261B"/>
<path d="M44.8 185V173L49.3 167L53.8 173V176H62.8V185Z" fill="#6B5B4C" stroke="#FBF7EF" stroke-width="1.5"/>
<path d="M99.3 185V173L103.8 167L108.3 173V176H117.3V185Z" fill="#6B5B4C" stroke="#FBF7EF" stroke-width="1.5"/>
<path d="M148.1 184V176L154.1 170L160.1 176V184Z" fill="#6B5B4C" stroke="#FBF7EF" stroke-width="1.5"/>
<path d="M185.0 184V176L191.0 170L197.0 176V184Z" fill="#6B5B4C" stroke="#FBF7EF" stroke-width="1.5"/>
<path d="M210.2 185V173L214.7 167L219.2 173V176H228.2V185Z" fill="#6B5B4C" stroke="#FBF7EF" stroke-width="1.5"/>
<path d="M234.8 185V173L239.3 167L243.8 173V176H252.8V185Z" fill="#6B5B4C" stroke="#FBF7EF" stroke-width="1.5"/>
<rect x="261.7" y="170" width="10" height="15" rx="2" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/>
<rect x="286.4" y="170" width="10" height="15" rx="2" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/>
<text x="0" y="211" font-size="13" font-weight="400" text-anchor="start" fill="#33261B">Ten points in <tspan font-weight="700">16.1</tspan> rounds, opponents in <tspan font-weight="700">14.7</tspan></text>
<line x1="8.0" x2="360.0" y1="232" y2="232" stroke="#DDD2BD"/>
<text x="0" y="251" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">Start</text>
<line x1="96.0" x2="96.0" y1="232" y2="237" stroke="#B9A98F"/><text x="96" y="251" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">5</text>
<line x1="184.0" x2="184.0" y1="232" y2="237" stroke="#B9A98F"/><text x="184" y="251" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">10 rounds</text>
<line x1="272.0" x2="272.0" y1="232" y2="237" stroke="#B9A98F"/><text x="272" y="251" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">15</text>
<line x1="360.0" x2="360.0" y1="232" y2="237" stroke="#B9A98F"/><text x="360" y="251" font-size="13" font-weight="400" text-anchor="middle" fill="#6B5B4C">20</text>
<path d="M2.0 282V274L8.0 268L14.0 274V282Z" fill="#6B5B4C" stroke="#FBF7EF" stroke-width="1.5"/><text x="21" y="281" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">Settlement</text>
<path d="M103.0 283V271L107.5 265L112.0 271V274H121.0V283Z" fill="#6B5B4C" stroke="#FBF7EF" stroke-width="1.5"/><text x="125" y="281" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">City</text>
<rect x="171.0" y="268" width="10" height="15" rx="2" fill="#FBF7EF" stroke="#6B5B4C" stroke-width="2"/><text x="189" y="281" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">A point from cards</text>
<path d="M2.0 297H14.0L8.0 307Z" fill="#33261B"/><text x="21" y="307" font-size="13" font-weight="400" text-anchor="start" fill="#6B5B4C">When the average opponent gets there</text>
</svg>
<figcaption>Two of the 54 places for the first settlement on a real board. Each symbol is one more point on the fastest plan the calculation found, after playing out the rest of the opening. The most productive place ranks 17th: it’s slower to ten points, and it leaves the opponents better off.</figcaption>
</figure>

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
