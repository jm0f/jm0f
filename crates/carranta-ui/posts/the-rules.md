title: The rules of Carranta
date: 2027-01-01
by: The Carranta team
summary: Carranta is a trading and settlement board game on a hex island, for three or four players. Here is every rule our tables play by, numbered so that you can point to one. This is what the software enforces, for people and bots alike.
---
## In short

- **Three or four players** settle an island of 19 hexes. Dice decide which hexes produce resources, and resources pay for roads, settlements, cities and development cards.
- **The first player with 10 victory points on their own turn wins.**
- **Everyone plays by the same rules.** The software refuses any move that breaks them, whoever makes it.

## 1. The board

- **1.1** The island has 19 hexes: 4 forest, 4 pasture, 4 fields, 3 hills, 3 mountains and 1 desert. They are placed at random.
- **1.2** Pieces go on the 54 **intersections**, where hexes meet, and the 72 **edges** between them. Intersections and edges on the coast count too.
- **1.3** Every hex except the desert gets a number. The numbers are always laid in the same order, in a spiral from a random corner of the island, counterclockwise and skipping the desert: 5, 2, 6, 3, 8, 10, 9, 12, 11, 4, 8, 10, 9, 4, 5, 6, 3, 11.
- **1.4** A 6 or an 8 never lies next to another 6 or 8. A board where that happens is dealt again.
- **1.5** There are nine ports: four that trade any resource at 3:1, and one for each resource at 2:1. Their nine places on the coast are the same on every board, and which port stands where is random. Each covers two neighbouring intersections.
- **1.6** The robber starts on the desert.

## 2. The pieces

- **2.1** Each player has 15 roads, 5 settlements and 4 cities. When they run out, they run out.
- **2.2** The bank starts with 19 cards of each resource.
- **2.3** There are 25 development cards, shuffled: 14 Militia, 5 Victory Point, 2 Road Building, 2 Invention and 2 Monopoly.

## 3. Setting up

- **3.1** Seats are drawn at random when the game starts, and the first seat begins.
- **3.2** In seat order, each player places one settlement, and one road touching it.
- **3.3** Then, in reverse order and starting with the last player, each places a second settlement, and one road touching that one.
- **3.4** The distance rule (6.4) applies. Starting settlements don’t need to connect to your other pieces.
- **3.5** Your second settlement gives you one resource card for each hex around it, except the desert.

## 4. A turn

Play goes round in seat order. Each turn has these steps:

1. **Before the roll,** you may play a development card, if you have one you didn’t buy this turn.
2. **Roll two dice.** On a 7, follow section 5. On anything else, the hexes with that number produce.
3. **Act.** Trade, build, buy development cards and play one if you haven’t yet, in any order and as often as you can pay for it.
4. **End your turn.**

### Production

- **4.1** Forest gives wood, hills give brick, pasture gives wool, fields give wheat and mountains give ore. The desert gives nothing.
- **4.2** Each settlement on a producing hex earns 1 card, and each city 2. This goes for every player, whoever rolled.
- **4.3** The hex with the robber on it produces nothing.
- **4.4** If the bank can’t pay everyone what they are owed of a resource, nobody gets any of that resource. If only one player is owed it, they take what is left.

## 5. Sevens and the robber

- **5.1** When a 7 is rolled, nothing is produced.
- **5.2** Every player with more than 7 resource cards gives half of them back to the bank, rounded down. They choose which. Development cards don’t count.
- **5.3** The player who rolled then moves the robber to a different hex. Any other hex is allowed, including the desert.
- **5.4** If opponents have settlements or cities on that hex, the player chooses one of them and takes a resource card from them at random. If the chosen player has no cards, nothing is taken.
- **5.5** Nobody can trade or build until this is finished. Then the turn carries on as usual.
- **5.6** The robber stops production only. It doesn’t stop building, trading or the use of a port.

## 6. Building

| What | Cost | Victory points |
|---|---|--:|
| Road | 1 brick, 1 wood | 0 |
| Settlement | 1 brick, 1 wood, 1 wool, 1 wheat | 1 |
| City | 2 wheat, 3 ore | 2 |
| Development card | 1 wool, 1 wheat, 1 ore | 0 or 1 |

- **6.1** Cards you pay go back to the bank.
- **6.2** A road goes on an empty edge and must connect to one of your own roads, settlements or cities. You can’t continue through an intersection where an opponent has built.
- **6.3** A settlement goes on an empty intersection that one of your own roads reaches.
- **6.4** **The distance rule:** no settlement may be built on an intersection directly next to one that already has a settlement or city, whoever owns it.
- **6.5** A city replaces one of your own settlements. You get that settlement piece back and can build it again elsewhere.
- **6.6** Pieces never move once they are built, and you can’t reserve a place.

## 7. Trading

### With the bank

- **7.1** Give 4 cards of one resource and take 1 of another.
- **7.2** With a settlement or city on a 3:1 port, give 3 instead. On a 2:1 port, give 2 of the resource that port trades. You always pay the best rate you have.
- **7.3** You can’t take a resource the bank has run out of.

### With other players

- **7.4** Players trade only during the action step, and the player whose turn it is must be one of the two parties. Either of them can make the offer.
- **7.5** An offer can have any number of cards and any mix of resources on each side.
- **7.6** Both sides must give something, and no resource may be on both sides. So there are no gifts, no loans and no promises.
- **7.7** Only resource cards can be traded.
- **7.8** Your offer is open to everyone who may take it, or to one player if you choose. You can withdraw it, and nobody has to accept.
- **7.9** The first player to accept gets the trade, as long as both sides still have the cards at that moment.
- **7.10** Offers end with the turn. Each player can make up to 20 per turn, and up to 8 can be open at once.

This is what we call the **full market** on our statistics page. Our software also has two smaller versions, one card for one card and no trading between players, which we use for training and testing.

## 8. Development cards

- **8.1** Buying a card gives you the top one of the pile. You can buy as many as you can pay for until the pile runs out. Played cards don’t go back.
- **8.2** You may play one card per turn, before or after rolling, and not one you bought that turn. Victory Point cards are never played (8.7).
- **8.3** **Militia:** move the robber and take a card, as in 5.3 and 5.4. If you play it before rolling and then roll a 7, the robber moves again.
- **8.4** **Road Building:** place up to 2 roads for free. All the placement rules still apply, and a road you haven’t placed by the end of the turn is lost.
- **8.5** **Invention:** take any 2 resource cards from the bank, the same or different. If the bank has run out of one, you don’t get that card.
- **8.6** **Monopoly:** name a resource, and every opponent gives you all the cards they have of it.
- **8.7** **Victory Point:** worth 1 point from the moment you buy it. Only you can see it, and it counts towards winning straight away.

## 9. Bonus points

- **9.1** **Longest Road, 2 points.** It goes to the first player with an unbroken route of at least 5 roads.
- **9.2** Your route is the longest single path you can trace without using a road twice. Side branches don’t add to it, loops do, and an opponent’s settlement or city on an intersection cuts it.
- **9.3** To take the bonus from its holder you need a strictly longer route. On a tie, the holder keeps it.
- **9.4** If the holder’s route is cut and is no longer the longest, the bonus goes to the one player who now has the longest route of 5 or more. If several are tied, nobody has it until one pulls ahead.
- **9.5** **Largest Militia, 2 points.** It goes to the first player who has played 3 Militia cards, and passes to anyone who has played strictly more than its holder.

## 10. Winning

- **10.1** You win as soon as you have 10 or more points during your own turn. The game ends there.
- **10.2** You can’t win during somebody else’s turn. If you reach 10 points then, by getting Longest Road for example, you win as soon as your own turn starts, unless somebody else has won first.
- **10.3** Settlements count 1, cities 2, each of the two bonuses 2, and Victory Point cards 1.

## 11. What everyone can see

- **11.1** The board, every building, all dice rolls, trades and played cards are public. So is the number of resource and development cards each player has.
- **11.2** Which resource cards you hold is private, although much of it can be worked out from what you’ve received and spent. Which development cards you hold is private too.
- **11.3** Only the two players involved see which card the robber took.

## 12. At an online table

These are settings of the table, not rules of the game.

- **12.1** The host can set a turn clock. When your time runs out, the software rolls for you if you haven’t, and then ends your turn. If the game is waiting for something you can’t skip, such as a starting settlement or moving the robber, it picks an allowed move at random.
- **12.2** Giving cards back after a 7 has its own time limit, 25 seconds unless the host changes it. After that, the cards are picked at random.

## Changes

**January 2027.** Three changes, for games started from now on:

- If you start your turn with 10 points, you win straight away. Before, a mistake in our software made you wait until you built something, for instance.
- Any development card can be played before rolling. Before, only the Militia could. Our bots still hold the others until after the roll, because that’s how they learned to play.
- The ports are shuffled for every board. Before, each was always in the same place.

Older games keep the rules they were played by. Our statistics page counts them together with the new ones.

**Earlier.** Playing a Militia before rolling could skip the roll, and everybody’s production with it. We fixed that. The few games it affected can’t be replayed, so they aren’t in our statistics.
