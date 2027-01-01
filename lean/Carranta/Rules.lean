/-
The rules of Carranta, the part without development cards or deals between
players: turns, the income from a roll, sevens and the robber, building, trading
with the bank, and winning.

Left out, and supplied from outside where a rule needs them: the setup round,
development cards, trades between players, and who holds the longest road or the
largest militia (`bonus`).

Cards are counted in `Int`, not `Nat`, on purpose. `Nat` has no negative
numbers and rounds `2 - 3` up to `0`, so a rule that spent cards nobody had
would look fine. With `Int` it goes below zero, and we have to prove it cannot.
-/
namespace Carranta

abbrev Player := Fin 4
/-- Brick, wood, wool, wheat, ore. -/
abbrev Res := Fin 5
abbrev Hex := Fin 19
abbrev Vertex := Fin 54
abbrev Edge := Fin 72

def allHexes : List Hex := List.finRange 19
def allVertices : List Vertex := List.finRange 54
def allEdges : List Edge := List.finRange 72

/-- What is fixed once the island is laid out. -/
structure Board where
  terrain : Hex → Option Res
  number : Hex → Nat
  corner : Hex → Vertex → Bool
  ends : Edge → Vertex × Vertex
  /-- Port 0 takes any card at 3 to 1; port `r + 1` takes `r` at 2 to 1. -/
  port : Fin 6 → Vertex → Bool

inductive Phase where
  | setup
  | preRoll
  | main
  /-- A seven was rolled and somebody still owes cards to the bank. -/
  | discard
  /-- The robber has to move. `early` is a militia played before the roll, after
  which the roll is still to come. -/
  | rob (early : Bool)
  | over (winner : Player)
  deriving DecidableEq, Repr

structure State where
  seats : Nat
  turn : Player
  phase : Phase
  robber : Hex
  hand : Player → Res → Int
  bank : Res → Int
  /-- Who has built here, and whether it is a city. -/
  building : Vertex → Option (Player × Bool)
  road : Edge → Option Player
  /-- Points from outside the model: longest road, largest militia, cards. -/
  bonus : Player → Nat
  /-- Cards each player still has to give up after a seven. -/
  owes : Player → Nat

inductive Move where
  | roll (a b : Nat)
  /-- `bonus` is who holds what afterwards: a road can win the longest road. -/
  | road (e : Edge) (bonus : Player → Nat)
  /-- A settlement can cut somebody's longest road, so it says so too. -/
  | settle (v : Vertex) (bonus : Player → Nat)
  | city (v : Vertex)
  | trade (give take : Res)
  /-- One card of what `p` owes. -/
  | discard (p : Player) (r : Res)
  /-- Move the robber and rob somebody. `card` is what the draw came up with,
  which is chance, like the dice. -/
  | rob (h : Hex) (victim : Option Player) (card : Option Res)
  | endTurn

/-! ### Counting -/

/-- The four hands of one resource, added up. -/
def sum4 (f : Player → Int) : Int := f 0 + f 1 + f 2 + f 3

/-- Cards in one hand. -/
def size (s : State) (p : Player) : Int :=
  s.hand p 0 + s.hand p 1 + s.hand p 2 + s.hand p 3 + s.hand p 4

def worth (p : Player) : Option (Player × Bool) → Nat
  | some (q, city) => if q = p then (if city then 2 else 1) else 0
  | none => 0

def points (s : State) (p : Player) : Nat :=
  (allVertices.map fun v => worth p (s.building v)).sum + s.bonus p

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

def nothing : Res → Int := fun _ => 0

def roadCost : Res → Int
  | 0 => 1 | 1 => 1 | _ => 0

def settlementCost : Res → Int
  | 4 => 0 | _ => 1

def cityCost : Res → Int
  | 3 => 2 | 4 => 3 | _ => 0

def canPay (s : State) (p : Player) (cost : Res → Int) : Prop :=
  ∀ r, cost r ≤ s.hand p r

instance (s p cost) : Decidable (canPay s p cost) :=
  inferInstanceAs (Decidable (∀ r, cost r ≤ s.hand p r))

/-! ### Income -/

/-- What a roll owes a player, before asking whether the bank has it. -/
def owed (b : Board) (s : State) (total : Nat) (p : Player) (r : Res) : Nat :=
  (allHexes.map fun h =>
    if b.number h = total ∧ h ≠ s.robber ∧ b.terrain h = some r then
      (allVertices.map fun v => if b.corner h v then worth p (s.building v) else 0).sum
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

/-! ### Where things may be built -/

def touches (b : Board) (e : Edge) (v : Vertex) : Bool :=
  (b.ends e).1 == v || (b.ends e).2 == v

def owns (s : State) (p : Player) (v : Vertex) : Bool :=
  match s.building v with
  | some (q, _) => q == p
  | none => false

/-- A road can grow from `v`: the player has a building or a road there, and
no opponent has built on it. -/
def growsFrom (b : Board) (s : State) (p : Player) (v : Vertex) : Bool :=
  owns s p v ||
    ((s.building v).isNone && allEdges.any fun e => s.road e == some p && touches b e v)

def roadSpot (b : Board) (s : State) (p : Player) (e : Edge) : Bool :=
  (s.road e).isNone && (growsFrom b s p (b.ends e).1 || growsFrom b s p (b.ends e).2)

/-- Empty, with no building next door. -/
def spaced (b : Board) (s : State) (v : Vertex) : Bool :=
  (s.building v).isNone &&
    allEdges.all fun e =>
      !touches b e v || ((s.building (b.ends e).1).isNone && (s.building (b.ends e).2).isNone)

def settlementSpot (b : Board) (s : State) (p : Player) (v : Vertex) : Bool :=
  spaced b s v && allEdges.any fun e => s.road e == some p && touches b e v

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
  { s with phase := if ∃ p, 0 < s.owes p then .discard else .rob false }

/-- An opponent of whoever's turn it is has built next to the hex. -/
def stands (b : Board) (s : State) (h : Hex) (p : Player) : Bool :=
  p != s.turn && allVertices.any fun v => b.corner h v && owns s p v

/-- Who can be robbed there, and of what. If anybody can be, somebody must be;
and an empty hand yields nothing, but only an empty hand. -/
def robbery (b : Board) (s : State) (h : Hex) : Option Player → Option Res → Prop
  | some v, some c => stands b s h v ∧ 1 ≤ s.hand v c
  | some v, none => stands b s h v ∧ ∀ r, s.hand v r = 0
  | none, none => ∀ p, stands b s h p = false
  | none, some _ => False

instance (b s h v c) : Decidable (robbery b s h v c) := by
  cases v <;> cases c <;> unfold robbery <;> infer_instance

def taken (s : State) : Option Player → Option Res → State
  | some v, some c => steal s s.turn v c
  | _, _ => s

/-! ### Turns and winning -/

def next (s : State) : Player :=
  if h : s.turn.val + 1 < s.seats ∧ s.turn.val + 1 < 4 then ⟨s.turn.val + 1, h.2⟩ else 0

/-- The player whose turn it is wins if they have the points. -/
def claim (s : State) : State :=
  if winning ≤ points s s.turn then { s with phase := .over s.turn } else s

/-- One move, or `none` if the rules do not allow it.

`atStart` is whether ten points win as one's own turn begins. That is the rule
(R-11.1); `false` is how the game worked before the third revision. -/
def step (b : Board) (atStart : Bool) (s : State) : Move → Option State
  | .roll x y =>
    if s.phase = .preRoll ∧ 1 ≤ x ∧ x ≤ 6 ∧ 1 ≤ y ∧ y ≤ 6 then
      if x + y = 7 then some (afterDiscards { s with owes := half s })
      else some { produce b s (x + y) with phase := .main }
    else none
  | .road e bonus =>
    if s.phase = .main ∧ roadSpot b s s.turn e ∧ canPay s s.turn roadCost
        ∧ roads s s.turn < 15 then
      some (claim { exchange s s.turn roadCost nothing with
        road := fun f => if f = e then some s.turn else s.road f, bonus })
    else none
  | .settle v bonus =>
    if s.phase = .main ∧ settlementSpot b s s.turn v ∧ canPay s s.turn settlementCost
        ∧ settlements s s.turn < 5 then
      some (claim { exchange s s.turn settlementCost nothing with
        building := fun w => if w = v then some (s.turn, false) else s.building w, bonus })
    else none
  | .city v =>
    if s.phase = .main ∧ s.building v = some (s.turn, false) ∧ canPay s s.turn cityCost
        ∧ cities s s.turn < 4 then
      some (claim { exchange s s.turn cityCost nothing with
        building := fun w => if w = v then some (s.turn, true) else s.building w })
    else none
  | .trade give take =>
    if s.phase = .main ∧ give ≠ take ∧ rate b s s.turn give ≤ s.hand s.turn give
        ∧ 1 ≤ s.bank take then
      some (exchange s s.turn
        (fun r => if r = give then rate b s s.turn give else 0)
        (fun r => if r = take then 1 else 0))
    else none
  | .discard p r =>
    if s.phase = .discard ∧ 0 < s.owes p ∧ 1 ≤ s.hand p r then
      some (afterDiscards { exchange s p (fun q => if q = r then 1 else 0) nothing with
        owes := fun q => if q = p then s.owes q - 1 else s.owes q })
    else none
  | .rob h victim card =>
    match s.phase with
    | .rob early =>
      if h ≠ s.robber ∧ robbery b s h victim card then
        some (claim { taken s victim card with
          robber := h, phase := if early then .preRoll else .main })
      else none
    | _ => none
  | .endTurn =>
    if s.phase = .main then
      let t := { s with turn := next s, phase := .preRoll }
      some (if atStart then claim t else t)
    else none

end Carranta
