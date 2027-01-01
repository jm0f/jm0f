import Carranta.Proofs
/-
What is proved about every game, stated in full. `Played b s` says that `s` can
come up in a real game on the island `b`: an empty board, a shuffled deck, and
then any moves the rules allow and any dice, for however long.
-/
namespace Carranta

/-! ### Every game -/

/-- `s` can come up in a game that begins at `start`. -/
inductive Reachable (b : Board) (start : State) : State → Prop where
  | refl : Reachable b start start
  | move {s s' m} : Reachable b start s → step b true s m = some s' → Reachable b start s'

/-- A position in a real game: an empty board, a deck with the right cards in
any order, and then any moves and any dice. -/
def Played (b : Board) (s : State) : Prop :=
  ∃ robber deck, deck.count (0 : Card) = 14 ∧ deck.count (1 : Card) = 5
    ∧ Reachable b (start robber deck) s

theorem start_good {robber : Hex} {deck : List Card} (m : deck.count 0 = 14)
    (v : deck.count 1 = 5) : Good (start robber deck) := by
  refine ⟨⟨⟨fun _ => rfl, fun _ _ => Int.le_refl 0, fun _ => by show (0 : Int) ≤ 19; decide⟩,
    ⟨by show deck.count 0 + 0 + 0 = 14; omega, by show deck.count 1 + 0 = 5; omega,
      fun _ _ => Nat.le_refl 0⟩,
    ⟨(fun _ e => nomatch e), (fun _ e => nomatch e), fun _ _ => by show 0 < 3; decide⟩⟩, ?_, ?_⟩
  · refine ⟨?_, fun p => ?_, fun e h => absurd rfl h, rfl⟩
    · show buildings (fun _ => none) ≤ 0; decide
    · have : points (start robber deck) p = 0 := by
        show built (fun _ => none) p + 0 + 0 + 0 = 0
        revert p; decide
      omega
  · exact fun _ => rfl

theorem good {b : Board} {s : State} (h : Played b s) : Good s := by
  obtain ⟨_, _, m, v, r⟩ := h
  induction r with
  | refl => exact start_good m v
  | move _ e ih => exact step_good ih e

/-! ### The statements themselves -/

section
variable {b : Board} {s : State}

/-- **Cards are never created or lost.** -/
theorem cards_conserved (h : Played b s) (c : Res) :
    s.bank c + s.hand 0 c + s.hand 1 c + s.hand 2 c + s.hand 3 c = 19 := by
  have := (good h).sound.cards.total c
  simp only [sum4] at this; omega

/-- **Nobody, and not the bank either, holds a negative number of cards.** -/
theorem never_negative (h : Played b s) (c : Res) : 0 ≤ s.bank c ∧ ∀ p, 0 ≤ s.hand p c :=
  ⟨(good h).sound.cards.bank c, fun p => (good h).sound.cards.hand p c⟩

/-- **Nobody wins outside their own turn, or without ten points.** -/
theorem wins_on_own_turn {w} (h : Played b s) (e : s.phase = .over w) :
    w = s.turn ∧ 10 ≤ points s w := by
  have := (good h).phased
  simpa [Phased, e, winning] using this

/-- **Ten points on one's own turn end the game at once.** -/
theorem ten_points_end_it (h : Played b s) (e : 10 ≤ points s s.turn) :
    s.phase = .over s.turn := by
  have g := (good h).phased
  unfold Phased at g
  split at g
  · have := g.1.cap s.turn; split at this <;> omega
  · have := g.1.cap s.turn; split at this <;> omega
  · have := g.1.cap s.turn; split at this <;> omega
  · have := g.1.cap s.turn; split at this <;> omega
  · simp only [winning] at g; omega
  · next w c => rw [c, g.1]
  · simp only [winning] at g; omega

/-- **Nothing can be played once the game is over.** -/
theorem over_is_over {a w m} (e : s.phase = .over w) : step b a s m = none := by
  cases m <;> simp [step, allowed, besideNew, canPlay, e]

/-- **After a seven, nobody is asked for more cards than they hold.** -/
theorem can_pay_debts (h : Played b s) (e : s.phase = .discard) (p : Player) :
    (s.owes p : Int) ≤ size s p := by
  have g := (good h).phased
  simp only [Phased, e] at g; exact g.2.2 p

/-- **Whoever has the longest road has a route of five roads or more, and no
player has a longer one.** -/
theorem longest_road_earned {p} (h : Played b s) (e : s.longestRoad = some p) :
    ∃ v es, Route s.road (ownerOf s.building) p v [] es ∧ 5 ≤ es.length
      ∧ ∀ q w fs, Route s.road (ownerOf s.building) q w [] fs → fs.length ≤ es.length := by
  obtain ⟨five, most⟩ := (good h).sound.awards.road p e
  obtain ⟨v, es, r, l⟩ := longest_is_route (road := s.road) (owner := ownerOf s.building) (p := p)
  refine ⟨v, es, r, by omega, fun q w fs k => ?_⟩
  have := no_longer_route k; have := most q; omega

/-- **Whoever has the largest militia has played three or more, and nobody has
played more.** -/
theorem largest_militia_earned {p} (h : Played b s) (e : s.largestMilitia = some p) :
    3 ≤ s.militia p ∧ ∀ q, s.militia q ≤ s.militia p :=
  (good h).sound.awards.army p e

/-- **The fourteen militia are always in the deck, in a hand or played, and the
five cards worth a point in the deck or in a hand.** -/
theorem cards_of_the_deck (h : Played b s) :
    s.deck.count 0 + add4 (fun p => s.held p 0) + add4 s.militia = 14
      ∧ s.deck.count 1 + add4 (fun p => s.held p 1) = 5 :=
  ⟨(good h).sound.deck.militia, (good h).sound.deck.points⟩

theorem claim_robber (s : State) : (claim s).robber = s.robber := by
  unfold claim; split <;> rfl

/-- **The robber always moves to another tile.** -/
theorem robber_moves {a s' h v c} (e : step b a s (.rob h v c) = some s') :
    s'.robber = h ∧ h ≠ s.robber := by
  obtain ⟨k, rfl⟩ := step_allowed e
  exact ⟨claim_robber _, k.2.1⟩

/-- Some other tile, and a robbery the rules allow there. -/
theorem can_rob (h : Cards s.bank s.hand) : ∃ t v c, t ≠ s.robber ∧ robbery s t v c := by
  have other : ∃ t : Hex, t ≠ s.robber := by
    by_cases z : s.robber = 0
    · exact ⟨1, by rw [z]; decide⟩
    · exact ⟨0, fun e => z e.symm⟩
  obtain ⟨t, ht⟩ := other
  by_cases any : ∃ p, stands s t p = true
  · obtain ⟨p, hp⟩ := any
    by_cases card : ∃ c, 1 ≤ s.hand p c
    · obtain ⟨c, hc⟩ := card; exact ⟨t, some p, some c, ht, hp, hc⟩
    · refine ⟨t, some p, none, ht, hp, fun r => ?_⟩
      have := h.hand p r
      have : ¬ 1 ≤ s.hand p r := fun k => card ⟨r, k⟩
      omega
  · refine ⟨t, none, none, ht, fun p => ?_⟩
    cases k : stands s t p
    · rfl
    · exact absurd ⟨p, k⟩ any

/-- **The game never gets stuck**: until somebody has won, there is a move. -/
theorem never_stuck (h : Played b s) (on : ∀ w, s.phase ≠ .over w) :
    ∃ m s', step b true s m = some s' := by
  suffices ∃ m, allowed b s m by
    obtain ⟨m, k⟩ := this
    exact ⟨m, _, by unfold step; rw [ite_eq_left k]⟩
  have g := good h
  have ph := g.phased
  have edge : ∀ v : Vertex, ∃ e, touches e v = true := by decide +kernel
  cases e : s.phase with
  | over w => exact absurd e (on w)
  | setupSettle second =>
    have few : buildings s.building ≤ 7 := by
      cases second <;> simp only [Phased, e] at ph <;> have := ph.1.few <;> omega
    obtain ⟨v, free⟩ := room few
    exact ⟨.firstSettle v, by cases second <;> simp [e], free⟩
  | setupRoad second v =>
    obtain ⟨x, t⟩ := edge v
    have bare : s.road x = none := by
      cases second <;> simp only [Phased, e] at ph <;> exact ph.2.2.2 x t
    exact ⟨.firstRoad x, by simp [besideNew, e, t], bare⟩
  | preRoll => exact ⟨.roll 1 1, e, by decide⟩
  | main => exact ⟨.endTurn, e⟩
  | discard =>
    simp only [Phased, e] at ph
    obtain ⟨_, ⟨p, due⟩, enough⟩ := ph
    have := enough p
    have card : ∃ c, 1 ≤ s.hand p c := by
      apply Classical.byContradiction
      intro none
      have no : ∀ c, ¬ 1 ≤ s.hand p c := fun c k => none ⟨c, k⟩
      have a := no 0; have b := no 1; have c := no 2; have d := no 3; have f := no 4
      unfold size at this; omega
    obtain ⟨c, hc⟩ := card
    exact ⟨.discard p c, e, due, hc⟩
  | rob =>
    obtain ⟨t, v, c, k⟩ := can_rob g.sound.cards
    exact ⟨.rob t v c, e, k⟩

end

/-! ### The old rule missed a win -/

/-- Player 0 is about to end their turn. Player 1 has four cities and five
roads around one hex, which is the longest road: ten points. -/
def waiting : State :=
  { start 0 (List.replicate 14 0 ++ List.replicate 5 1) with
    phase := .main
    building := fun v => if v ∈ cityCorners then some (1, true) else none
    road := fun e => if e ∈ ring then some 1 else none
    longestRoad := some 1 }
where
  /-- Every other corner of the first hex, and one corner far away. -/
  cityCorners : List Vertex := [0, 7, 9, 53]
  /-- Five of the six edges around that hex. -/
  ring : List Edge := [0, 1, 6, 8, 9]

/-- The position breaks none of the promises. -/
theorem waiting_good : Good waiting := by
  refine ⟨⟨⟨by decide, by decide, by decide⟩, ⟨by decide, by decide, by decide⟩,
    ⟨fun p e => ?_, (fun _ e => nomatch e), fun _ q => by show 0 < 3; decide⟩⟩, ?_⟩
  · cases e; decide +kernel
  · show points waiting 0 < winning; decide +kernel

theorem next_of_waiting {b : Board} (two : 2 ≤ b.seats) : next b waiting.turn = 1 := by
  show (if h : 0 + 1 < b.seats ∧ 0 + 1 < 4 then (⟨0 + 1, h.2⟩ : Player) else 0) = 1
  rw [dite_eq_left ⟨by omega, by omega⟩]; rfl

/-- Before the third revision, player 1's turn began with ten points and no win. -/
theorem old_rule_missed_a_win (b : Board) (two : 2 ≤ b.seats) :
    ∃ s, step b false waiting .endTurn = some s
      ∧ s.turn = 1 ∧ 10 ≤ points s 1 ∧ s.phase = .preRoll :=
  ⟨_, rfl, next_of_waiting two, (by decide +kernel : 10 ≤ points waiting 1), rfl⟩

/-- The rule as it is now gives player 1 the game. -/
theorem new_rule_gives_it (b : Board) (two : 2 ≤ b.seats) :
    ∃ s, step b true waiting .endTurn = some s ∧ s.phase = .over 1 := by
  obtain ⟨s, e, turn, ten, _⟩ := old_rule_missed_a_win b two
  have e' : step b true waiting .endTurn = some (claim s) := by
    have : s = result b false waiting .endTurn := (step_allowed e).2.symm
    rw [this]; rfl
  refine ⟨_, e', ?_⟩
  unfold claim
  rw [turn, ite_eq_left (by exact ten)]

end Carranta
