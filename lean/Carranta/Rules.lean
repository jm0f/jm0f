import Carranta.Roads
/-
The rules of Carranta: setup, turns, the income from a roll, sevens and the
robber, building, development cards, trading with the bank and with each other,
the longest road, the largest militia, and winning.

Cards are counted in `Int`, not `Nat`, on purpose. `Nat` has no negative
numbers and rounds `2 - 3` up to `0`, so a rule that spent cards nobody had
would look fine. With `Int` it goes below zero, and we have to prove it cannot.
-/
namespace Carranta

/-- Brick, wood, wool, wheat, ore. -/
abbrev Res := Fin 5
/-- Militia, victory point, monopoly, road building, invention. -/
abbrev Card := Fin 5

/-- How much trading between players a table allows. -/
inductive Trading where
  | off
  /-- One card for one card. -/
  | single
  | full
  deriving DecidableEq

/-- What is fixed once the island is laid out. -/
structure Board where
  terrain : Hex → Option Res
  number : Hex → Nat
  /-- Port 0 takes any card at 3 to 1; port `r + 1` takes `r` at 2 to 1. -/
  port : Fin 6 → Vertex → Bool
  seats : Nat
  trading : Trading

inductive Phase where
  /-- Placing a settlement before the game, in the first or `second` round. -/
  | setupSettle (second : Bool)
  /-- And the road next to it. -/
  | setupRoad (second : Bool) (beside : Vertex)
  | preRoll
  | main
  /-- A seven was rolled and somebody still owes cards to the bank. -/
  | discard
  /-- The robber has to move. -/
  | rob
  | over (winner : Player)
  deriving DecidableEq, Repr

/-- Both sides are as the player who made the offer sees them. -/
structure Offer where
  by_ : Player
  /-- One player, or anybody. -/
  to : Option Player
  give : Res → Nat
  want : Res → Nat

structure State where
  turn : Player
  phase : Phase
  robber : Hex
  hand : Player → Res → Int
  bank : Res → Int
  /-- Who has built here, and whether it is a city. -/
  building : Vertex → Option (Player × Bool)
  road : Edge → Option Player
  /-- Cards each player still has to give up after a seven. -/
  owes : Player → Nat
  /-- The development cards nobody has bought, in order. -/
  deck : List Card
  held : Player → Card → Nat
  /-- Of those, the ones bought this turn. -/
  fresh : Player → Card → Nat
  /-- Militia each player has played. -/
  militia : Player → Nat
  longestRoad : Option Player
  largestMilitia : Option Player
  /-- This turn: has it rolled, played a card, and is it owed roads by one? -/
  rolled : Bool
  played : Bool
  freeRoads : Nat
  offers : List Offer
  /-- Offers each player has made this turn. -/
  made : Player → Nat

inductive Move where
  | firstSettle (v : Vertex)
  | firstRoad (e : Edge)
  | roll (a b : Nat)
  | road (e : Edge)
  | settle (v : Vertex)
  | city (v : Vertex)
  | trade (give take : Res)
  /-- One card of what `p` owes. -/
  | discard (p : Player) (r : Res)
  /-- Move the robber and rob somebody. `card` is what the draw came up with,
  which is chance, like the dice. -/
  | rob (h : Hex) (victim : Option Player) (card : Option Res)
  | buy
  | playMilitia
  | playRoads
  | playInvention (a b : Res)
  | playMonopoly (r : Res)
  | offer (o : Offer)
  | accept (i : Nat) (p : Player)
  | withdraw (i : Nat) (p : Player)
  | endTurn

def players : List Player := List.finRange 4
def resources : List Res := List.finRange 5

/-! ### Counting -/

/-- Something each player has, added up. -/
def sum4 (f : Player → Int) : Int := f 0 + f 1 + f 2 + f 3

/-- Cards in one hand. -/
def size (s : State) (p : Player) : Int :=
  s.hand p 0 + s.hand p 1 + s.hand p 2 + s.hand p 3 + s.hand p 4

def worth (p : Player) : Option (Player × Bool) → Nat
  | some (q, city) => if q = p then (if city then 2 else 1) else 0
  | none => 0

def built (building : Vertex → Option (Player × Bool)) (p : Player) : Nat :=
  (allVertices.map fun v => worth p (building v)).sum

/-- Settlements, cities, the two awards, and the cards that are worth one. -/
def points (s : State) (p : Player) : Nat :=
  built s.building p + (if s.longestRoad = some p then 2 else 0)
    + (if s.largestMilitia = some p then 2 else 0) + s.held p 1

def winning : Nat := 10

def settlements (s : State) (p : Player) : Nat :=
  allVertices.countP fun v => s.building v == some (p, false)

def cities (s : State) (p : Player) : Nat :=
  allVertices.countP fun v => s.building v == some (p, true)

def roads (s : State) (p : Player) : Nat :=
  allEdges.countP fun e => s.road e == some p

/-! ### Cards changing hands -/

/-- Player `p` gives the bank some cards and takes some back. -/
def exchange (s : State) (p : Player) (give take : Res → Int) : State :=
  { s with
    hand := fun q r => if q = p then s.hand q r - give r + take r else s.hand q r
    bank := fun r => s.bank r + give r - take r }

/-- One card goes from `v` to `p`. -/
def steal (s : State) (p v : Player) (c : Res) : State :=
  { s with
    hand := fun q r =>
      if r = c then
        if q = v then s.hand q r - 1 else if q = p then s.hand q r + 1 else s.hand q r
      else s.hand q r }

/-- Two players swap what an offer says. -/
def swap (s : State) (o : Offer) (p : Player) : State :=
  { s with
    hand := fun q r =>
      if q = o.by_ then s.hand q r - o.give r + o.want r
      else if q = p then s.hand q r + o.give r - o.want r
      else s.hand q r }

def nothing : Res → Int := fun _ => 0

def one (c : Res) : Res → Int := fun r => if r = c then 1 else 0

def roadCost : Res → Int
  | 0 => 1 | 1 => 1 | _ => 0

def settlementCost : Res → Int
  | 4 => 0 | _ => 1

def cityCost : Res → Int
  | 3 => 2 | 4 => 3 | _ => 0

def cardCost : Res → Int
  | 0 => 0 | 1 => 0 | _ => 1

abbrev canPay (s : State) (p : Player) (cost : Res → Int) : Prop :=
  ∀ r, cost r ≤ s.hand p r

/-! ### Income -/

/-- What a roll owes a player, before asking whether the bank has it. -/
def owed (b : Board) (s : State) (total : Nat) (p : Player) (r : Res) : Nat :=
  (allHexes.map fun h =>
    if b.number h = total ∧ h ≠ s.robber ∧ b.terrain h = some r then
      (allVertices.map fun v => if corner h v then worth p (s.building v) else 0).sum
    else 0).sum

/-- What the bank pays. If it cannot pay everybody, nobody gets any, unless
only one player is owed, who takes what is left. -/
def paid (stock : Int) (owed : Player → Nat) (p : Player) : Int :=
  if sum4 (fun q => (owed q : Int)) ≤ stock then owed p
  else if 0 < owed p ∧ ∀ q, 0 < owed q → q = p then stock
  else 0

def produce (b : Board) (s : State) (total : Nat) : State :=
  { s with
    hand := fun p r => s.hand p r + paid (s.bank r) (fun q => owed b s total q r) p
    bank := fun r => s.bank r - sum4 (paid (s.bank r) fun q => owed b s total q r) }

/-- The second settlement earns a card from each tile around it. -/
def around (b : Board) (v : Vertex) (r : Res) : Nat :=
  allHexes.countP fun h => corner h v && b.terrain h == some r

/-! ### Where things may be built -/

def ownerOf (building : Vertex → Option (Player × Bool)) (v : Vertex) : Option Player :=
  (building v).map Prod.fst

def owns (s : State) (p : Player) (v : Vertex) : Bool := ownerOf s.building v == some p

/-- A road can grow from `v`: the player has a building or a road there, and
no opponent has built on it. -/
def growsFrom (s : State) (p : Player) (v : Vertex) : Bool :=
  owns s p v ||
    ((s.building v).isNone && allEdges.any fun e => s.road e == some p && touches e v)

def roadSpot (s : State) (p : Player) (e : Edge) : Bool :=
  (s.road e).isNone && (growsFrom s p (ends e).1 || growsFrom s p (ends e).2)

/-- Empty, with no building next door. -/
def spaced (building : Vertex → Option (Player × Bool)) (v : Vertex) : Bool :=
  (building v).isNone &&
    allEdges.all fun e =>
      !touches e v || ((building (ends e).1).isNone && (building (ends e).2).isNone)

def settlementSpot (s : State) (p : Player) (v : Vertex) : Bool :=
  spaced s.building v && allEdges.any fun e => s.road e == some p && touches e v

def hasPort (b : Board) (s : State) (p : Player) (k : Fin 6) : Bool :=
  allVertices.any fun v => b.port k v && owns s p v

def rate (b : Board) (s : State) (p : Player) (r : Res) : Int :=
  if hasPort b s p r.succ then 2 else if hasPort b s p 0 then 3 else 4

/-! ### Sevens and the robber -/

/-- More than seven cards, and half of them go, rounded down. -/
def half (s : State) (p : Player) : Nat :=
  if 7 < size s p then (size s p).toNat / 2 else 0

/-- Discards first, if there are any, and then the robber. -/
def afterDiscards (s : State) : State :=
  { s with phase := if ∃ p, 0 < s.owes p then .discard else .rob }

/-- An opponent of whoever's turn it is has built next to the hex. -/
def stands (s : State) (h : Hex) (p : Player) : Bool :=
  p != s.turn && allVertices.any fun v => corner h v && owns s p v

/-- Who can be robbed there, and of what. If anybody can be, somebody must be;
and an empty hand yields nothing, but only an empty hand. -/
def robbery (s : State) (h : Hex) : Option Player → Option Res → Prop
  | some v, some c => stands s h v ∧ 1 ≤ s.hand v c
  | some v, none => stands s h v ∧ ∀ r, s.hand v r = 0
  | none, none => ∀ p, stands s h p = false
  | none, some _ => False

instance (s h v c) : Decidable (robbery s h v c) := by
  cases v <;> cases c <;> unfold robbery <;> infer_instance

def taken (s : State) : Option Player → Option Res → State
  | some v, some c => steal s s.turn v c
  | _, _ => s

/-! ### The two awards -/

/-- The one player with exactly `n`, if there is one and only one. -/
def only (f : Player → Nat) (n : Nat) : Option Player :=
  match players.filter fun p => f p == n with
  | [p] => some p
  | _ => none

/-- Five roads at least. The holder keeps it while level with the best, and a
tie between others leaves it with nobody. -/
def awardRoad (len : Player → Nat) (holder : Option Player) : Option Player :=
  let top := best (players.map len)
  if top < 5 then none
  else match holder with
    | some h => if len h = top then some h else only len top
    | none => only len top

def updateRoad (s : State) : State :=
  { s with longestRoad := awardRoad (longest s.road (ownerOf s.building)) s.longestRoad }

/-- `p` has just played a militia. Three at least, and more than anybody else. -/
def awardMilitia (n : Player → Nat) (p : Player) (holder : Option Player) : Option Player :=
  if 3 ≤ n p ∧ ∀ q, q ≠ p → n q < n p then some p else holder

/-! ### Development cards -/

/-- One a turn, not one bought this turn, and no road still owed by another. -/
abbrev canPlay (s : State) (c : Card) : Prop :=
  (s.phase = .preRoll ∨ s.phase = .main) ∧ s.played = false ∧ s.freeRoads = 0
    ∧ s.fresh s.turn c < s.held s.turn c

def spend (s : State) (c : Card) : State :=
  { s with
    held := fun q d => if q = s.turn ∧ d = c then s.held q d - 1 else s.held q d
    played := true }

/-- A card from the bank, if it has one. -/
def grab (s : State) (r : Res) : State :=
  if 1 ≤ s.bank r then exchange s s.turn nothing (one r) else s

def monopoly (s : State) (c : Res) : State :=
  { s with
    hand := fun q r =>
      if r = c then (if q = s.turn then sum4 (fun p => s.hand p r) else 0) else s.hand q r }

/-! ### Deals between players -/

def count (f : Res → Nat) : Nat := f 0 + f 1 + f 2 + f 3 + f 4

abbrev holds (s : State) (p : Player) (c : Res → Nat) : Prop := ∀ r, (c r : Int) ≤ s.hand p r

/-- Something for something, no resource on both sides, and the player whose
turn it is always has a part in it. -/
abbrev fairOffer (b : Board) (s : State) (o : Offer) : Prop :=
  o.by_.val < b.seats
  ∧ (match o.to with
      | some t => t ≠ o.by_ ∧ t.val < b.seats ∧ (o.by_ = s.turn ∨ t = s.turn)
      | none => True)
  ∧ 0 < count o.give ∧ 0 < count o.want
  ∧ (∀ r, o.give r = 0 ∨ o.want r = 0)
  ∧ (b.trading = .single → count o.give = 1 ∧ count o.want = 1)

instance (b s o) : Decidable (fairOffer b s o) := by
  unfold fairOffer; cases o.to <;> infer_instance

/-- Whether an offer is open to `p`. -/
abbrev isFor (s : State) (o : Offer) (p : Player) : Prop :=
  p ≠ o.by_ ∧ (o.to = none ∨ o.to = some p) ∧ (o.by_ = s.turn ∨ p = s.turn)

/-- Take an offer off the table. The last one moves into its place. -/
def drop (l : List Offer) (i : Nat) : List Offer :=
  match l.getLast? with
  | some o => (l.set i o).dropLast
  | none => l

/-! ### Turns and winning -/

def next (b : Board) (t : Player) : Player :=
  if h : t.val + 1 < b.seats ∧ t.val + 1 < 4 then ⟨t.val + 1, h.2⟩ else 0

/-- Setup goes round the table and then back the other way. -/
def afterRoad (b : Board) (s : State) (second : Bool) : State :=
  match second with
  | false =>
    if s.turn.val + 1 < b.seats ∧ s.turn.val + 1 < 4
      then { s with turn := next b s.turn, phase := .setupSettle false }
      else { s with phase := .setupSettle true }
  | true =>
    if s.turn = 0 then { s with phase := .preRoll }
    else { s with turn := ⟨s.turn.val - 1, by omega⟩, phase := .setupSettle true }

/-- The player whose turn it is wins if they have the points. -/
def claim (s : State) : State :=
  if winning ≤ points s s.turn then { s with phase := .over s.turn } else s

/-! ### What is allowed, and what it does -/

/-- During setup a road goes next to the settlement just placed. -/
def besideNew (s : State) (e : Edge) : Bool :=
  match s.phase with
  | .setupRoad _ v => touches e v
  | _ => false

/-- There is an offer number `i`, and it is as `ok` says. -/
def onOffer (s : State) (i : Nat) (ok : Offer → Prop) : Prop :=
  ∃ o, s.offers[i]? = some o ∧ ok o

instance (s i ok) [DecidablePred ok] : Decidable (onOffer s i ok) :=
  match h : s.offers[i]? with
  | some o =>
    if k : ok o then .isTrue ⟨o, h, k⟩
    else .isFalse fun ⟨_, e, k'⟩ => k (by rw [h] at e; cases e; exact k')
  | none => .isFalse fun ⟨_, e, _⟩ => by rw [h] at e; cases e

def allowed (b : Board) (s : State) : Move → Prop
  | .firstSettle v =>
    (s.phase = .setupSettle false ∨ s.phase = .setupSettle true) ∧ spaced s.building v
  | .firstRoad e =>
    besideNew s e ∧ s.road e = none
  | .roll x y => s.phase = .preRoll ∧ 1 ≤ x ∧ x ≤ 6 ∧ 1 ≤ y ∧ y ≤ 6
  | .road e =>
    (s.phase = .main ∨ s.phase = .preRoll ∧ 0 < s.freeRoads) ∧ roadSpot s s.turn e
      ∧ roads s s.turn < 15 ∧ (0 < s.freeRoads ∨ canPay s s.turn roadCost)
  | .settle v =>
    s.phase = .main ∧ settlementSpot s s.turn v ∧ canPay s s.turn settlementCost
      ∧ settlements s s.turn < 5
  | .city v =>
    s.phase = .main ∧ s.building v = some (s.turn, false) ∧ canPay s s.turn cityCost
      ∧ cities s s.turn < 4
  | .trade give take =>
    s.phase = .main ∧ give ≠ take ∧ rate b s s.turn give ≤ s.hand s.turn give ∧ 1 ≤ s.bank take
  | .discard p r => s.phase = .discard ∧ 0 < s.owes p ∧ 1 ≤ s.hand p r
  | .rob h victim card => s.phase = .rob ∧ h ≠ s.robber ∧ robbery s h victim card
  | .buy => s.phase = .main ∧ s.deck ≠ [] ∧ canPay s s.turn cardCost
  | .playMilitia => canPlay s 0
  | .playRoads => canPlay s 3
  | .playInvention _ _ => canPlay s 4
  | .playMonopoly _ => canPlay s 2
  | .offer o =>
    s.phase = .main ∧ b.trading ≠ .off ∧ fairOffer b s o ∧ holds s o.by_ o.give
      ∧ s.made o.by_ < 20 ∧ s.offers.length < 8
  | .accept i p =>
    s.phase = .main ∧ p.val < b.seats
      ∧ onOffer s i fun o => isFor s o p ∧ holds s o.by_ o.give ∧ holds s p o.want
  | .withdraw i p =>
    s.phase = .main ∧ onOffer s i fun o => o.by_ = p
  | .endTurn => s.phase = .main

instance (b s m) : Decidable (allowed b s m) := by
  cases m <;> unfold allowed <;> infer_instance

/-- The position after a move that is allowed.

`atStart` is whether ten points win as one's own turn begins. That is the rule
(R-11.1); `false` is how the game worked before the third revision. -/
def result (b : Board) (atStart : Bool) (s : State) : Move → State
  | .firstSettle v =>
    let second := s.phase == .setupSettle true
    let s' := if second then exchange s s.turn nothing (fun r => around b v r) else s
    { s' with
      building := fun w => if w = v then some (s.turn, false) else s.building w
      phase := .setupRoad second v }
  | .firstRoad e =>
    let second := match s.phase with | .setupRoad second _ => second | _ => false
    afterRoad b { s with road := fun f => if f = e then some s.turn else s.road f } second
  | .roll x y =>
    if x + y = 7 then afterDiscards { s with owes := half s, rolled := true }
    else { produce b s (x + y) with phase := .main, rolled := true }
  | .road e =>
    let s' := if 0 < s.freeRoads then { s with freeRoads := s.freeRoads - 1 }
      else exchange s s.turn roadCost nothing
    claim (updateRoad { s' with road := fun f => if f = e then some s.turn else s.road f })
  | .settle v =>
    claim (updateRoad { exchange s s.turn settlementCost nothing with
      building := fun w => if w = v then some (s.turn, false) else s.building w })
  | .city v =>
    claim { exchange s s.turn cityCost nothing with
      building := fun w => if w = v then some (s.turn, true) else s.building w }
  | .trade give take =>
    exchange s s.turn (fun r => if r = give then rate b s s.turn give else 0) (one take)
  | .discard p r =>
    afterDiscards { exchange s p (one r) nothing with
      owes := fun q => if q = p then s.owes q - 1 else s.owes q }
  | .rob h victim card =>
    claim { taken s victim card with
      robber := h, phase := if s.rolled then .main else .preRoll }
  | .buy =>
    match s.deck with
    | [] => s
    | c :: rest =>
      claim { exchange s s.turn cardCost nothing with
        deck := rest
        held := fun q d => if q = s.turn ∧ d = c then s.held q d + 1 else s.held q d
        fresh := fun q d => if q = s.turn ∧ d = c then s.fresh q d + 1 else s.fresh q d }
  | .playMilitia =>
    let n := fun q => if q = s.turn then s.militia q + 1 else s.militia q
    claim { spend s 0 with
      militia := n
      largestMilitia := awardMilitia n s.turn s.largestMilitia
      phase := .rob }
  | .playRoads => { spend s 3 with freeRoads := 2 }
  | .playInvention x y => grab (grab (spend s 4) x) y
  | .playMonopoly r => monopoly (spend s 2) r
  | .offer o =>
    { s with
      offers := s.offers ++ [o]
      made := fun q => if q = o.by_ then s.made q + 1 else s.made q }
  | .accept i p =>
    match s.offers[i]? with
    | some o => { swap s o p with offers := drop s.offers i }
    | none => s
  | .withdraw i _ => { s with offers := drop s.offers i }
  | .endTurn =>
    let t := { s with
      turn := next b s.turn
      phase := .preRoll
      fresh := fun q c => if q = s.turn then 0 else s.fresh q c
      rolled := false
      played := false
      freeRoads := 0
      offers := []
      made := fun _ => 0 }
    if atStart then claim t else t

/-- One move, or `none` if the rules do not allow it. -/
def step (b : Board) (atStart : Bool) (s : State) (m : Move) : Option State :=
  if allowed b s m then some (result b atStart s m) else none

/-- An empty board, a full bank, and a shuffled deck. -/
def start (robber : Hex) (deck : List Card) : State where
  turn := 0
  phase := .setupSettle false
  robber := robber
  hand _ _ := 0
  bank _ := 19
  building _ := none
  road _ := none
  owes _ := 0
  deck := deck
  held _ _ := 0
  fresh _ _ := 0
  militia _ := 0
  longestRoad := none
  largestMilitia := none
  rolled := false
  played := false
  freeRoads := 0
  offers := []
  made _ := 0

end Carranta
