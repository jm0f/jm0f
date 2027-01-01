import Carranta
/-
Plays recorded games again under the Lean rules and compares every step.

    check <file from lean-trace>

For each position the engine reached it asks three things. Does the position
keep the promises the proofs are about? Do both sides allow the same moves?
And after the move that was played, is every card, building and road where the
engine has it?
-/
open Carranta

def nums (line : String) : Array Nat :=
  ((line.splitOn " ").drop 1).foldl (fun a w => match w.toNat? with
    | some n => a.push n | none => a) #[]

structure Shape where
  corners : Array Nat
  ends : Array Nat

def fin (n : Nat) [NeZero n] (k : Nat) : Fin n := Fin.ofNat n k

def readBoard (t : Shape) (b : Array Nat) : Board where
  terrain h := let k := b[2 * h.val]!; if c : k < 5 then some ⟨k, c⟩ else none
  number h := b[2 * h.val + 1]!
  corner h v := (List.range 6).any fun i => t.corners[6 * h.val + i]! == v.val
  ends e := (fin 54 t.ends[2 * e.val]!, fin 54 t.ends[2 * e.val + 1]!)
  port k v := b[38 + v.val]!.testBit k.val

def readPhase : Nat → Phase
  | 0 => .setup | 1 => .preRoll | 2 => .main | 3 => .discard
  | 4 => .rob false | 5 => .rob true | n + 6 => .over (fin 4 n)

/-- seats turn phase robber free, 20 cards, 5 in the bank, 4 bonuses, 54, 72,
and what 4 players owe. -/
def readState (a : Array Nat) : State where
  seats := a[0]!
  turn := fin 4 a[1]!
  phase := readPhase a[2]!
  robber := fin 19 a[3]!
  hand p r := a[5 + 5 * p.val + r.val]!
  bank r := a[25 + r.val]!
  bonus p := a[30 + p.val]!
  building v := match a[34 + v.val]! with
    | 0 => none
    | n => if n ≤ 4 then some (fin 4 (n - 1), false) else some (fin 4 (n - 5), true)
  road e := match a[88 + e.val]! with
    | 0 => none
    | n + 1 => some (fin 4 n)
  owes p := a[160 + p.val]!

def players : List Player := List.finRange 4
def resources : List Res := List.finRange 5

/-- Where two positions differ, in words. -/
def differences (x y : State) : List String :=
  (if x.turn = y.turn then [] else ["turn"]) ++
  (if x.phase = y.phase then [] else [s!"phase {repr x.phase} / {repr y.phase}"]) ++
  (if x.robber = y.robber then [] else ["robber"]) ++
  (if players.all fun p => resources.all fun r => x.hand p r == y.hand p r then [] else ["hands"]) ++
  (if resources.all fun r => x.bank r == y.bank r then [] else ["bank"]) ++
  (if players.all fun p => x.bonus p == y.bonus p then [] else ["bonus"]) ++
  -- Nothing is owed outside a discard; the engine clears it, the rules leave zeros.
  (if players.all fun p => x.phase ≠ .discard || x.owes p == y.owes p then [] else ["debts"]) ++
  (if allVertices.all fun v => x.building v == y.building v then [] else ["buildings"]) ++
  (if allEdges.all fun e => x.road e == y.road e then [] else ["roads"])

def seat (n : Nat) : Option Player := if n = 0 then none else some (fin 4 (n - 1))

def readMove (m : Array Nat) (after : State) : Option Move :=
  match m[0]! with
  | 1 => some (.roll m[1]! m[2]!)
  | 2 => some (.road (fin 72 m[1]!) after.bonus)
  | 3 => some (.settle (fin 54 m[1]!) after.bonus)
  | 4 => some (.city (fin 54 m[1]!))
  | 5 => some (.trade (fin 5 m[1]!) (fin 5 m[2]!))
  | 6 => some .endTurn
  | 7 => some (.discard (fin 4 m[1]!) (fin 5 m[2]!))
  | 8 => some (.rob (fin 19 m[1]!) (seat m[2]!) (if m[3]! = 0 then none else some (fin 5 (m[3]! - 1))))
  | _ => none

def kinds : Array String := #["", "rolls", "roads", "settlements", "cities", "bank trades", "ends of turn",
  "discards", "robberies"]

/-- Every move the Lean rules allow here, by the engine's numbers. -/
def allowed (b : Board) (s : State) : List Nat :=
  let ok (m : Move) : Bool := (step b true s m).isSome
  (if ok (.roll 1 1) then [1] else []) ++
  (if ok .endTurn then [6] else []) ++
  ((allEdges.filter fun e => ok (.road e s.bonus)).map fun e => 100 + e.val) ++
  ((allVertices.filter fun v => ok (.settle v s.bonus)).map fun v => 200 + v.val) ++
  ((allVertices.filter fun v => ok (.city v)).map fun v => 300 + v.val) ++
  (resources.flatMap fun g => (resources.filter fun t => ok (.trade g t)).map fun t =>
    400 + 5 * g.val + t.val) ++
  (if s.phase = .discard then
    players.flatMap fun p => (resources.filter fun r => ok (.discard p r)).map fun r =>
      500 + 5 * p.val + r.val
  else []) ++
  -- Any card the victim has will do: which one is drawn is not a choice.
  (if s.phase = .rob false ∨ s.phase = .rob true then
    allHexes.flatMap fun h => ((List.range 5).filter fun k =>
      let card := (seat k).bind fun v => resources.find? fun r => 1 ≤ s.hand v r
      ok (.rob h (seat k) card)).map fun k => 600 + 5 * h.val + k
  else [])

def keepsCards (s : State) : Bool :=
  resources.all fun r => s.bank r + sum4 (fun p => s.hand p r) == 19

def settledNow (s : State) : Bool :=
  match s.phase with
  | .over w => w == s.turn && winning ≤ points s w
  | _ => points s s.turn < winning

def payableNow (s : State) : Bool :=
  s.phase ≠ .discard || (players.any fun p => 0 < s.owes p) &&
    players.all fun p => (s.owes p : Int) ≤ size s p

structure Tally where
  games : Nat := 0
  wins : Nat := 0
  positions : Nat := 0
  lists : Nat := 0
  done : Array Nat := Array.replicate 9 0
  skipped : List (String × Nat) := []
  wrong : Nat := 0

def bump (l : List (String × Nat)) (k : String) : List (String × Nat) :=
  if l.any (·.1 == k) then l.map fun (n, c) => if n == k then (n, c + 1) else (n, c)
  else l ++ [(k, 1)]

def main (args : List String) : IO UInt32 := do
  let h ← IO.FS.Handle.mk args.head! .read
  let mut shape : Shape := ⟨#[], #[]⟩
  let mut board := readBoard shape (Array.replicate 92 0)
  let mut game := ""
  let mut claims := true
  let mut before : Option State := none
  let mut pending : Option (Array Nat × String) := none
  let mut free := 0
  let mut now : Option State := none
  let mut t : Tally := {}
  let mut line ← h.getLine
  while line != "" do
    let text := line.trimAsciiEnd.toString
    let n := nums text
    let mut bad : List String := []
    match text.take 1 |>.toString with
    | "T" => shape := ⟨n.extract 0 114, n.extract 114 258⟩
    | "G" =>
      game := text; claims := n[0]! == 1; before := none; pending := none
      t := { t with games := t.games + 1 }
    | "B" => board := readBoard shape n
    | "M" => pending := some (n, text); before := now
    | "S" =>
      let s := readState n
      free := n[4]!
      now := some s
      t := { t with positions := t.positions + 1 }
      if n[2]! ≥ 6 then t := { t with wins := t.wins + 1 }
      unless keepsCards s do bad := bad ++ ["cards do not add up to 19"]
      unless payableNow s do bad := bad ++ ["somebody owes more than they hold"]
      if claims && !settledNow s then bad := bad ++ ["ten points and no win, or the reverse"]
      if let (some b, some (m, words)) := (before, pending) then
        match readMove m s with
        | none => t := { t with skipped := bump t.skipped ((words.splitOn " ").getLast!) }
        | some move =>
          t := { t with done := t.done.modify m[0]! (· + 1) }
          match step board claims b move with
          | none => bad := bad ++ ["Lean refuses this move"]
          | some mine =>
            let d := differences mine s
            unless d.isEmpty do bad := bad ++ [s!"differs in {d}"]
    | "L" | "A" =>
      if let some s := now then
        -- Roads owed by a card are free, and cards are not in the model.
        let road (k : Nat) := free > 0 && 100 ≤ k && k < 200
        -- The engine offers discards one player at a time, and accepts them in
        -- any order. The rules have them all at once.
        let first := players.find? fun p => 0 < s.owes p
        let waits (k : Nat) := text.startsWith "L" && 500 ≤ k && k < 600 &&
          some ((k - 500) / 5) != first.map (·.val)
        let mine := (allowed board s).filter fun k => !road k && !waits k
        let theirs := n.toList.filter (!road ·)
        if s.phase ≠ .setup then
          t := { t with lists := t.lists + 1 }
          unless mine == theirs do
            bad := bad ++ [s!"allowed moves differ: Lean {mine}, engine {theirs}"]
    | _ => pure ()
    for b in bad do
      t := { t with wrong := t.wrong + 1 }
      if t.wrong ≤ 20 then IO.println s!"{game}: position {t.positions}: {b}"
    line ← h.getLine
  IO.println s!"{t.games} games, {t.wins} of them won, {t.positions} positions"
  IO.println s!"{t.lists} comparisons of the allowed moves, as offered and as accepted"
  for k in [1, 2, 3, 4, 5, 6, 7, 8] do IO.println s!"  compared {t.done[k]!} {kinds[k]!}"
  IO.println s!"compared {t.done.foldl (· + ·) 0} moves, skipped {(t.skipped.map (·.2)).sum}"
  for (k, c) in t.skipped do IO.println s!"  skipped {c} {k}"
  IO.println s!"{t.wrong} differences"
  return if t.wrong == 0 then 0 else 1
