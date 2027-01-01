import Carranta
/-
Plays recorded games again under the Lean rules and compares every step.

    check <file from lean-trace>

Each game must begin at `start`. For each position the engine reached it then
asks three things. Does the position keep the promises the proofs are about? Do
both sides allow the same moves? And after the move that was played, is every
part of the position as the engine has it?
-/
open Carranta

def nums (line : String) : Array Nat :=
  ((line.splitOn " ").drop 1).foldl (fun a w => match w.toNat? with
    | some n => a.push n | none => a) #[]

def fin (n : Nat) [NeZero n] (k : Nat) : Fin n := Fin.ofNat n k

/-- The island here is the engine's: the corners of each hex, the ends of each
edge. -/
def sameIsland (n : Array Nat) : Bool :=
  n.toList == hexCorners.flatten ++ edgeEnds.flatMap fun (a, b) => [a.val, b.val]

/-- 19 hexes and their numbers, 54 corners and their ports, and the trading. -/
def readBoard (seats : Nat) (b : Array Nat) : Board where
  terrain h := let k := b[2 * h.val]!; if c : k < 5 then some ⟨k, c⟩ else none
  number h := b[2 * h.val + 1]!
  port k v := b[38 + v.val]!.testBit k.val
  seats := seats
  trading := match b[92]! with | 0 => .off | 1 => .single | _ => .full

def readDeck (b : Array Nat) : List Card := (b.toList.drop 93).map (fin 5)

def readPhase (beside : Nat) : Nat → Phase
  | 0 => .setupSettle false | 1 => .setupSettle true
  | 2 => .setupRoad false (fin 54 beside) | 3 => .setupRoad true (fin 54 beside)
  | 4 => .preRoll | 5 => .main | 6 => .discard | 7 => .rob | n + 8 => .over (fin 4 n)

def seat (n : Nat) : Option Player := if n = 0 then none else some (fin 4 (n - 1))

/-- Twelve numbers: from, to, five given and five wanted. -/
def readOffer (a : Array Nat) (i : Nat) : Offer where
  by_ := fin 4 a[i]!
  to := seat a[i + 1]!
  give r := a[i + 2 + r.val]!
  want r := a[i + 7 + r.val]!

/-- The order is the one in `trace/src/main.rs`. -/
def readState (deck : List Card) (a : Array Nat) : State where
  turn := fin 4 a[1]!
  phase := readPhase a[217]! a[2]!
  robber := fin 19 a[3]!
  freeRoads := a[4]!
  hand p r := a[5 + 5 * p.val + r.val]!
  bank r := a[25 + r.val]!
  longestRoad := seat a[30]!
  largestMilitia := seat a[31]!
  rolled := a[32]! == 1
  played := a[33]! == 1
  building v := match a[34 + v.val]! with
    | 0 => none
    | n => if n ≤ 4 then some (fin 4 (n - 1), false) else some (fin 4 (n - 5), true)
  road e := seat a[88 + e.val]!
  owes p := a[160 + p.val]!
  held p c := a[164 + 5 * p.val + c.val]!
  fresh p c := a[184 + 5 * p.val + c.val]!
  militia p := a[204 + p.val]!
  made p := a[208 + p.val]!
  deck := deck.drop a[212]!
  offers := (List.range ((a.size - 218) / 12)).map fun i => readOffer a (218 + 12 * i)

def cards : List Card := List.finRange 5

def sameOffer (x y : Offer) : Bool :=
  x.by_ == y.by_ && x.to == y.to &&
    resources.all fun r => x.give r == y.give r && x.want r == y.want r

/-- Where two positions differ, in words. Every part of a position is here. -/
def differences (x y : State) : List String :=
  (if x.turn = y.turn then [] else ["turn"]) ++
  (if x.phase = y.phase then [] else [s!"phase {repr x.phase} / {repr y.phase}"]) ++
  (if x.robber = y.robber then [] else ["robber"]) ++
  (if players.all fun p => resources.all fun r => x.hand p r == y.hand p r then [] else ["hands"]) ++
  (if resources.all fun r => x.bank r == y.bank r then [] else ["bank"]) ++
  (if allVertices.all fun v => x.building v == y.building v then [] else ["buildings"]) ++
  (if allEdges.all fun e => x.road e == y.road e then [] else ["roads"]) ++
  (if players.all fun p => x.owes p == y.owes p then [] else ["debts"]) ++
  (if x.deck = y.deck then [] else ["deck"]) ++
  (if players.all fun p => cards.all fun c => x.held p c == y.held p c then [] else ["cards held"]) ++
  (if players.all fun p => cards.all fun c => x.fresh p c == y.fresh p c then [] else ["new cards"]) ++
  (if players.all fun p => x.militia p == y.militia p then [] else ["militia"]) ++
  (if x.longestRoad = y.longestRoad then [] else ["longest road"]) ++
  (if x.largestMilitia = y.largestMilitia then [] else ["largest militia"]) ++
  (if x.rolled = y.rolled then [] else ["rolled"]) ++
  (if x.played = y.played then [] else ["played a card"]) ++
  (if x.freeRoads = y.freeRoads then [] else ["free roads"]) ++
  (if x.offers.length == y.offers.length && (x.offers.zip y.offers).all fun (a, b) => sameOffer a b
    then [] else ["offers"]) ++
  (if players.all fun p => x.made p == y.made p then [] else ["offers made"])

def readMove (m : Array Nat) : Move :=
  match m[0]! with
  | 1 => .roll m[1]! m[2]!
  | 2 => .road (fin 72 m[1]!)
  | 3 => .settle (fin 54 m[1]!)
  | 4 => .city (fin 54 m[1]!)
  | 5 => .trade (fin 5 m[1]!) (fin 5 m[2]!)
  | 6 => .endTurn
  | 7 => .discard (fin 4 m[1]!) (fin 5 m[2]!)
  | 8 => .rob (fin 19 m[1]!) (seat m[2]!) (if m[3]! = 0 then none else some (fin 5 (m[3]! - 1)))
  | 9 => .firstSettle (fin 54 m[1]!)
  | 10 => .firstRoad (fin 72 m[1]!)
  | 11 => .buy
  | 12 => .playMilitia
  | 13 => .playRoads
  | 14 => .playInvention (fin 5 m[1]!) (fin 5 m[2]!)
  | 15 => .playMonopoly (fin 5 m[1]!)
  | 16 => .offer (readOffer m 1)
  | 17 => .accept m[1]! (fin 4 m[2]!)
  | _ => .withdraw m[1]! (fin 4 m[2]!)

def kinds : Array String := #["", "rolls", "roads", "settlements", "cities", "bank trades", "ends of turn",
  "discards", "robberies", "first settlements", "first roads", "cards bought", "militia played",
  "road cards", "invention cards", "monopoly cards", "offers made", "offers taken", "offers withdrawn"]

/-- Every move the Lean rules allow here, by the engine's numbers, except offers,
of which there is no end. -/
def every (b : Board) (s : State) : List Nat :=
  let ok (m : Move) : Bool := decide (allowed b s m)
  let some' {α} (l : List α) (m : α → Move) (k : α → Nat) := (l.filter fun x => ok (m x)).map k
  let pairs := resources.flatMap fun x => resources.map fun y => (x, y)
  let asks := (List.range 9).flatMap fun i => players.map fun p => (i, p)
  (if ok (.roll 1 1) then [1] else []) ++
  (if ok .endTurn then [6] else []) ++
  (if ok .buy then [7] else []) ++
  (if ok .playMilitia then [8] else []) ++
  (if ok .playRoads then [9] else []) ++
  some' resources .playMonopoly (10 + ·.val) ++
  some' pairs (fun (x, y) => .playInvention x y) (fun (x, y) => 20 + 5 * x.val + y.val) ++
  some' allEdges .road (100 + ·.val) ++
  some' allVertices .settle (200 + ·.val) ++
  some' allVertices .city (300 + ·.val) ++
  some' pairs (fun (x, y) => .trade x y) (fun (x, y) => 400 + 5 * x.val + y.val) ++
  some' (players.flatMap fun p => resources.map fun r => (p, r)) (fun (p, r) => .discard p r)
    (fun (p, r) => 500 + 5 * p.val + r.val) ++
  -- Any card the victim has will do: which one is drawn is not a choice.
  some' (if s.phase = .rob then allHexes.flatMap fun h => (List.range 5).map fun k => (h, k) else [])
    (fun (h, k) => .rob h (seat k) ((seat k).bind fun v => resources.find? fun r => 1 ≤ s.hand v r))
    (fun (h, k) => 600 + 5 * h.val + k) ++
  some' allVertices .firstSettle (700 + ·.val) ++
  some' allEdges .firstRoad (800 + ·.val) ++
  some' asks (fun (i, p) => .withdraw i p) (fun (i, p) => 900 + 4 * i + p.val) ++
  some' asks (fun (i, p) => .accept i p) (fun (i, p) => 1000 + 4 * i + p.val)

/-- What the engine accepts but does not list, for reasons of its own. -/
def unlisted (rules3 : Bool) (s : State) (k : Nat) : Bool :=
  -- Discards are listed one player at a time and accepted in any order.
  (500 ≤ k && k < 600 && some ((k - 500) / 5) != (players.find? fun p => 0 < s.owes p).map (·.val))
  -- The two cards of an invention are listed in one order only.
  || (20 ≤ k && k < 45 && (k - 20) % 5 < (k - 20) / 5)
  -- Games under older rules did not list these cards before the roll.
  || (!rules3 && s.phase = .preRoll && 9 ≤ k && k < 45)

/-- An offer whose maker can no longer pay. The engine still lists taking it, and
refuses when it is tried: leaving it out would give away the maker's hand. -/
def stale (b : Board) (s : State) (k : Nat) : Bool :=
  1000 ≤ k && match s.offers[(k - 1000) / 4]? with
    | some o =>
      let p := fin 4 (k - 1000)
      s.phase = .main && p.val < b.seats && decide (isFor s o p) && decide (holds s p o.want)
        && !decide (holds s o.by_ o.give)
    | none => false

def keepsPromises (rules3 : Bool) (s : State) : List String :=
  (if resources.all fun r => s.bank r + sum4 (fun p => s.hand p r) == 19 then []
    else ["cards do not add up to 19"]) ++
  (if s.deck.count 0 + add4 (fun p => s.held p 0) + add4 s.militia == 14
      && s.deck.count 1 + add4 (fun p => s.held p 1) == 5 then []
    else ["the deck does not add up"]) ++
  (if s.phase ≠ .discard || (players.any fun p => 0 < s.owes p) &&
      players.all fun p => (s.owes p : Int) ≤ size s p then []
    else ["somebody owes more than they hold"]) ++
  (if !rules3 || (match s.phase with
      | .over w => w == s.turn && winning ≤ points s w
      | _ => points s s.turn < winning) then []
    else ["ten points and no win, or the reverse"])

structure Tally where
  games : Nat := 0
  wins : Nat := 0
  positions : Nat := 0
  lists : Nat := 0
  asked : Nat := 0
  fair : Nat := 0
  done : Array Nat := Array.replicate 19 0
  wrong : Nat := 0

def main (args : List String) : IO UInt32 := do
  let h ← IO.FS.Handle.mk args.head! .read
  let mut numbers : Array Nat := #[]
  let mut board := readBoard 4 (Array.replicate 118 0)
  let mut game := ""
  let mut rules3 := true
  let mut first := true
  let mut before : Option State := none
  let mut pending : Option (Array Nat) := none
  let mut now : Option State := none
  let mut t : Tally := {}
  let mut line ← h.getLine
  while line != "" do
    let text := line.trimAsciiEnd.toString
    let n := nums text
    let mut bad : List String := []
    match text.take 1 |>.toString with
    | "T" => unless sameIsland n do bad := ["the island has another shape"]
    | "G" =>
      game := text; rules3 := n[0]! == 1; first := true; before := none; pending := none
      t := { t with games := t.games + 1 }
    | "B" => numbers := n
    | "M" => pending := some n; before := now
    | "S" =>
      let s := readState (readDeck numbers) n
      now := some s
      t := { t with positions := t.positions + 1 }
      if n[2]! ≥ 8 then t := { t with wins := t.wins + 1 }
      bad := keepsPromises rules3 s
      unless players.all fun p => points s p == n[213 + p.val]! do bad := bad ++ ["points"]
      if first then
        board := readBoard n[0]! numbers; first := false
        -- The robber begins on the desert.
        unless board.terrain s.robber == none do bad := bad ++ ["the robber's first tile"]
        let d := differences (start s.robber (readDeck numbers)) s
        unless d.isEmpty do bad := bad ++ [s!"starts differently in {d}"]
      if let (some b, some m) := (before, pending) then
        t := { t with done := t.done.modify m[0]! (· + 1) }
        match step board rules3 b (readMove m) with
        | none => bad := bad ++ [s!"Lean refuses {m}"]
        | some mine =>
          let d := differences mine s
          unless d.isEmpty do bad := bad ++ [s!"{m} differs in {d}"]
    | "L" | "A" =>
      if let some s := now then
        let all := every board s
        let mine := if text.startsWith "L" then
            (all.filter fun k => !unlisted rules3 s k) ++
              (if s.offers.isEmpty then [] else
                ((List.range 36).map (1000 + ·)).filter (stale board s))
          else all
        t := { t with lists := t.lists + 1 }
        unless mine.mergeSort == n.toList do
          bad := [s!"allowed moves differ: Lean {mine}, engine {n.toList}"]
    | "O" =>
      if let some s := now then
        t := { t with asked := t.asked + 1, fair := t.fair + n[0]! }
        unless decide (allowed board s (.offer (readOffer n 1))) == (n[0]! == 1) do
          bad := [s!"Lean and the engine disagree about the offer {n}"]
    | _ => bad := ["a line nobody can read"]
    for b in bad do
      t := { t with wrong := t.wrong + 1 }
      if t.wrong ≤ 20 then IO.println s!"{game}: position {t.positions}: {b}"
    line ← h.getLine
  IO.println s!"{t.games} games, {t.wins} of them won, {t.positions} positions"
  IO.println s!"{t.lists} comparisons of the allowed moves, as listed and as accepted"
  IO.println s!"{t.asked} made-up offers, {t.fair} of them allowed"
  for k in List.range 18 do IO.println s!"  compared {t.done[k + 1]!} {kinds[k + 1]!}"
  IO.println s!"compared {t.done.foldl (· + ·) 0} moves, skipped 0"
  IO.println s!"{t.wrong} differences"
  return if t.wrong == 0 then 0 else 1
