import Carranta.Rules
/-
What is true of every game played by `Carranta.step`, however long and whatever
the dice do.
-/
namespace Carranta

/-- Nineteen of each resource, all of them somewhere, and nobody in debt. -/
structure Cards (s : State) : Prop where
  total : ∀ r, s.bank r + sum4 (fun p => s.hand p r) = 19
  hand : ∀ p r, 0 ≤ s.hand p r
  bank : ∀ r, 0 ≤ s.bank r

/-- The game is over exactly when the player whose turn it is has ten points,
and then it is that player who won. -/
def Settled (s : State) : Prop :=
  match s.phase with
  | .over w => w = s.turn ∧ winning ≤ points s w
  | _ => points s s.turn < winning

/-- While cards are owed, somebody owes some and nobody owes more than they hold. -/
def Payable (s : State) : Prop :=
  s.phase = .discard → (∃ p, 0 < s.owes p) ∧ ∀ p, (s.owes p : Int) ≤ size s p

structure Good (s : State) : Prop where
  cards : Cards s
  settled : Settled s
  payable : Payable s

/-! ### Cards -/

theorem four (p : Player) : p = 0 ∨ p = 1 ∨ p = 2 ∨ p = 3 := by
  revert p; decide

theorem exchange_cards {s : State} {p : Player} {give take : Res → Int} (h : Cards s)
    (g0 : ∀ r, 0 ≤ give r) (g : ∀ r, give r ≤ s.hand p r)
    (t0 : ∀ r, 0 ≤ take r) (t : ∀ r, take r ≤ s.bank r) :
    Cards (exchange s p give take) where
  total r := by
    have := h.total r
    rcases four p with rfl | rfl | rfl | rfl <;> simp [exchange, sum4] at * <;> omega
  hand q r := by
    have := h.hand q r; have := g r; have := t0 r
    simp only [exchange]
    split
    · subst q; omega
    · omega
  bank r := by
    have := h.bank r; have := g0 r; have := t r
    simp only [exchange]; omega

theorem pay_cards {s : State} {p : Player} {cost : Res → Int} (h : Cards s)
    (c0 : ∀ r, 0 ≤ cost r) (c : canPay s p cost) : Cards (exchange s p cost nothing) :=
  exchange_cards h c0 c (fun _ => Int.le_refl 0) h.bank

theorem paid_nonneg {stock : Int} (h : 0 ≤ stock) (o : Player → Nat) (p : Player) :
    0 ≤ paid stock o p := by
  unfold paid; split
  · omega
  · split <;> omega

/-- The bank never pays out more than it has. -/
theorem paid_le {stock : Int} (h : 0 ≤ stock) (o : Player → Nat) :
    sum4 (paid stock o) ≤ stock := by
  by_cases all : sum4 (fun q => (o q : Int)) ≤ stock
  · have e : paid stock o = fun q => (o q : Int) := by funext q; simp [paid, all]
    rw [e]; exact all
  · by_cases one : ∃ p, 0 < o p ∧ ∀ q, 0 < o q → q = p
    · obtain ⟨p, hp, only⟩ := one
      have rest : ∀ q, q ≠ p → paid stock o q = 0 := by
        intro q hq
        have : ¬ 0 < o q := fun c => hq (only q c)
        simp [paid, all, this]
      have mine : paid stock o p = stock := by
        unfold paid; rw [ite_eq_right all, ite_eq_left ⟨hp, only⟩]
      unfold sum4
      rcases four p with rfl | rfl | rfl | rfl
      · rw [mine, rest 1 (by decide), rest 2 (by decide), rest 3 (by decide)]; omega
      · rw [mine, rest 0 (by decide), rest 2 (by decide), rest 3 (by decide)]; omega
      · rw [mine, rest 0 (by decide), rest 1 (by decide), rest 3 (by decide)]; omega
      · rw [mine, rest 0 (by decide), rest 1 (by decide), rest 2 (by decide)]; omega
    · have none : ∀ q, paid stock o q = 0 := by
        intro q
        have : ¬ (0 < o q ∧ ∀ q', 0 < o q' → q' = q) := fun c => one ⟨q, c⟩
        simp only [paid, all, this, ite_false]
      simp only [sum4, none]; omega

theorem produce_cards {b : Board} {s : State} {n : Nat} (h : Cards s) :
    Cards (produce b s n) where
  total r := by
    have := h.total r
    simp only [produce, sum4] at *; omega
  hand p r := by
    have := h.hand p r
    have := paid_nonneg (h.bank r) (fun q => owed b s n q r) p
    simp only [produce]; omega
  bank r := by
    have := paid_le (h.bank r) (fun q => owed b s n q r)
    simp only [produce]; omega

theorem steal_cards {s : State} {p v : Player} {c : Res} (h : Cards s) (ne : v ≠ p)
    (has : 1 ≤ s.hand v c) : Cards (steal s p v c) where
  total r := by
    have := h.total r
    by_cases e : r = c
    · rcases four p with rfl | rfl | rfl | rfl <;> rcases four v with rfl | rfl | rfl | rfl <;>
        first | exact absurd rfl ne | (simp [steal, sum4, e] at *; omega)
    · simpa [steal, e] using this
  hand q r := by
    have := h.hand q r
    simp only [steal]
    split
    · next e =>
      subst e; split
      · next e => subst e; omega
      · split <;> omega
    · omega
  bank := h.bank

theorem taken_cards {b : Board} {s : State} {h : Hex} {v : Option Player} {c : Option Res}
    (k : Cards s) (r : robbery b s h v c) : Cards (taken s v c) := by
  cases v <;> cases c <;> try exact k
  have ne := r.1
  simp only [stands, Bool.and_eq_true, bne_iff_ne] at ne
  exact steal_cards k ne.1 r.2

theorem rate_nonneg (b : Board) (s : State) (p : Player) (r : Res) : 0 ≤ rate b s p r := by
  unfold rate; split
  · decide
  · split <;> decide

/-! ### Winning -/

theorem claim_cards {s : State} (h : Cards s) : Cards (claim s) := by
  unfold claim; split
  · exact ⟨h.total, h.hand, h.bank⟩
  · exact h

/-- Whenever the claim is checked, it settles who has won. -/
theorem claim_settled {s : State} (h : ∀ w, s.phase ≠ .over w) : Settled (claim s) := by
  unfold claim; split
  · next won => exact ⟨rfl, won⟩
  · next lost =>
    unfold Settled; split
    · next w e => exact absurd e (h w)
    · omega

theorem settled_open {s : State} (h : Settled s) (e : ∀ w, s.phase ≠ .over w) :
    points s s.turn < winning := by
  unfold Settled at h; split at h
  · next w c => exact absurd c (e w)
  · exact h

theorem taken_points (s : State) (v c) (p : Player) : points (taken s v c) p = points s p := by
  cases v <;> cases c <;> rfl

/-! ### Owing cards -/

theorem claim_payable {s : State} (h : s.phase ≠ .discard) : Payable (claim s) := by
  unfold claim Payable; split
  · intro e; cases e
  · exact fun e => absurd e h

theorem after_payable {s : State} (h : ∀ p, (s.owes p : Int) ≤ size s p) :
    Payable (afterDiscards s) := by
  intro e
  simp only [afterDiscards] at e
  split at e
  · next some => exact ⟨some, h⟩
  · cases e

theorem after_open {s : State} (h : points s s.turn < winning) : Settled (afterDiscards s) := by
  unfold Settled afterDiscards
  by_cases c : ∃ p, 0 < s.owes p <;> simp only [c, ite_true, ite_false] <;> exact h

theorem half_le {s : State} (h : Cards s) (p : Player) : (half s p : Int) ≤ size s p := by
  have := h.hand p
  have a := this 0; have b := this 1; have c := this 2; have d := this 3; have e := this 4
  unfold half size; split <;> omega

theorem five (r : Res) : r = 0 ∨ r = 1 ∨ r = 2 ∨ r = 3 ∨ r = 4 := by
  revert r; decide

/-- Giving up one card makes the hand one smaller, and no other. -/
theorem discard_size (s : State) (p q : Player) (r : Res) :
    size (exchange s p (fun t => if t = r then 1 else 0) nothing) q
      = if q = p then size s q - 1 else size s q := by
  by_cases e : q = p
  · rcases five r with rfl | rfl | rfl | rfl | rfl <;>
      simp [size, exchange, nothing, e] <;> omega
  · simp [size, exchange, e]

/-! ### Every move keeps the promises -/

theorem step_good {b : Board} {s s' : State} {m : Move} (h : Good s)
    (e : step b true s m = some s') : Good s' := by
  obtain ⟨cards, settled, payable⟩ := h
  cases m with
  | roll x y =>
    simp only [step] at e
    split at e
    · next c =>
      have open' := settled_open settled (by simp [c.1])
      split at e <;> cases e
      · exact ⟨⟨cards.total, cards.hand, cards.bank⟩, after_open open', after_payable (half_le cards)⟩
      · have k := produce_cards (b := b) (n := x + y) cards
        exact ⟨⟨k.total, k.hand, k.bank⟩, open', fun e => by cases e⟩
    · cases e
  | road r bonus =>
    simp only [step] at e
    split at e
    · next c =>
      cases e
      have k := pay_cards cards (by decide) c.2.2.1
      exact ⟨claim_cards ⟨k.total, k.hand, k.bank⟩, claim_settled (by simp [exchange, c.1]),
        claim_payable (by simp [exchange, c.1])⟩
    · cases e
  | settle v bonus =>
    simp only [step] at e
    split at e
    · next c =>
      cases e
      have k := pay_cards cards (by decide) c.2.2.1
      exact ⟨claim_cards ⟨k.total, k.hand, k.bank⟩, claim_settled (by simp [exchange, c.1]),
        claim_payable (by simp [exchange, c.1])⟩
    · cases e
  | city v =>
    simp only [step] at e
    split at e
    · next c =>
      cases e
      have k := pay_cards cards (by decide) c.2.2.1
      exact ⟨claim_cards ⟨k.total, k.hand, k.bank⟩, claim_settled (by simp [exchange, c.1]),
        claim_payable (by simp [exchange, c.1])⟩
    · cases e
  | trade give take =>
    simp only [step] at e
    split at e
    · next c =>
      cases e
      obtain ⟨ph, ne, enough, stock⟩ := c
      have open' := settled_open settled (by simp [ph])
      refine ⟨exchange_cards cards ?_ ?_ ?_ ?_, ?_, fun e => by simp [exchange, ph] at e⟩
      · intro r; split
        · exact rate_nonneg ..
        · omega
      · intro r; split
        · next q => subst q; exact enough
        · exact cards.hand _ _
      · intro r; split <;> omega
      · intro r; split
        · next q => subst q; exact stock
        · exact cards.bank _
      · simp only [Settled, exchange, ph]; exact open'
    · cases e
  | discard p r =>
    simp only [step] at e
    split at e
    · next c =>
      cases e
      obtain ⟨ph, due, has⟩ := c
      have open' := settled_open settled (by simp [ph])
      have k : Cards (exchange s p (fun q => if q = r then 1 else 0) nothing) := by
        refine pay_cards cards ?_ ?_
        · intro q; split <;> omega
        · intro q; dsimp only; split
          · next e => subst e; exact has
          · exact cards.hand _ _
      refine ⟨⟨k.total, k.hand, k.bank⟩, after_open open', after_payable ?_⟩
      intro q
      have old := (payable ph).2 q
      have now := discard_size s p q r
      change ((if q = p then s.owes q - 1 else s.owes q : Nat) : Int)
        ≤ size (exchange s p (fun t => if t = r then 1 else 0) nothing) q
      rw [now]
      split
      · next e => subst e; omega
      · exact old
    · cases e
  | rob h victim card =>
    simp only [step] at e
    split at e
    · next early ph =>
      split at e
      · next c =>
        cases e
        have k := taken_cards cards c.2
        refine ⟨claim_cards ⟨k.total, k.hand, k.bank⟩, claim_settled ?_, claim_payable ?_⟩
        · intro w; cases early <;> simp
        · cases early <;> simp
      · cases e
    · cases e
  | endTurn =>
    simp only [step] at e
    split at e
    · cases e
      exact ⟨claim_cards ⟨cards.total, cards.hand, cards.bank⟩, claim_settled (by simp),
        claim_payable (by simp)⟩
    · cases e

/-- Every position that can come up from `start`. -/
inductive Reachable (b : Board) (start : State) : State → Prop where
  | refl : Reachable b start start
  | move {s s' m} : Reachable b start s → step b true s m = some s' → Reachable b start s'

theorem reachable_good {b : Board} {start s : State} (h : Good start)
    (r : Reachable b start s) : Good s := by
  induction r with
  | refl => exact h
  | move _ e ih => exact step_good ih e

/-! ### The statements themselves -/

/-- **Cards are never created or lost.** -/
theorem cards_conserved {b start s} (h : Good start) (r : Reachable b start s) (c : Res) :
    s.bank c + s.hand 0 c + s.hand 1 c + s.hand 2 c + s.hand 3 c = 19 := by
  have := (reachable_good h r).cards.total c
  simp only [sum4] at this; omega

/-- **Nobody, and not the bank either, holds a negative number of cards.** -/
theorem never_negative {b start s} (h : Good start) (r : Reachable b start s) (c : Res) :
    0 ≤ s.bank c ∧ ∀ p, 0 ≤ s.hand p c :=
  ⟨(reachable_good h r).cards.bank c, fun p => (reachable_good h r).cards.hand p c⟩

/-- **Nobody wins outside their own turn, or without ten points.** -/
theorem wins_on_own_turn {b start s w} (h : Good start) (r : Reachable b start s)
    (e : s.phase = .over w) : w = s.turn ∧ 10 ≤ points s w := by
  have := (reachable_good h r).settled
  simpa [Settled, e, winning] using this

/-- **Ten points on one's own turn end the game at once.** -/
theorem ten_points_end_it {b start s} (h : Good start) (r : Reachable b start s)
    (e : 10 ≤ points s s.turn) : s.phase = .over s.turn := by
  have g := (reachable_good h r).settled
  unfold Settled at g; split at g
  · next w c => rw [c, g.1]
  · simp only [winning] at g; omega

/-- **Nothing can be played once the game is over.** -/
theorem over_is_over {b a s w m} (e : s.phase = .over w) : step b a s m = none := by
  cases m <;> simp [step, e]

/-- **After a seven, nobody is asked for more cards than they hold.** -/
theorem can_pay_debts {b start s} (h : Good start) (r : Reachable b start s)
    (e : s.phase = .discard) (p : Player) : (s.owes p : Int) ≤ size s p :=
  ((reachable_good h r).payable e).2 p

theorem claim_robber (s : State) : (claim s).robber = s.robber := by
  unfold claim; split <;> rfl

/-- **The robber always moves to another tile.** -/
theorem robber_moves {b a s s' h v c} (e : step b a s (.rob h v c) = some s') :
    s'.robber = h ∧ h ≠ s.robber := by
  simp only [step] at e
  split at e
  · split at e
    · next k =>
      cases e
      exact ⟨claim_robber _, k.1⟩
    · cases e
  · cases e

/-- Some other tile, and a robbery the rules allow there. -/
theorem can_rob (b : Board) {s : State} (h : Cards s) :
    ∃ t v c, t ≠ s.robber ∧ robbery b s t v c := by
  have other : ∃ t : Hex, t ≠ s.robber := by
    by_cases z : s.robber = 0
    · exact ⟨1, by rw [z]; decide⟩
    · exact ⟨0, fun e => z e.symm⟩
  obtain ⟨t, ht⟩ := other
  by_cases any : ∃ p, stands b s t p = true
  · obtain ⟨p, hp⟩ := any
    by_cases card : ∃ c, 1 ≤ s.hand p c
    · obtain ⟨c, hc⟩ := card; exact ⟨t, some p, some c, ht, hp, hc⟩
    · refine ⟨t, some p, none, ht, hp, fun r => ?_⟩
      have := h.hand p r
      have : ¬ 1 ≤ s.hand p r := fun k => card ⟨r, k⟩
      omega
  · refine ⟨t, none, none, ht, fun p => ?_⟩
    cases k : stands b s t p
    · rfl
    · exact absurd ⟨p, k⟩ any

/-- **The game never gets stuck**: until somebody has won, there is a move. -/
theorem never_stuck {b start s} (h : Good start) (r : Reachable b start s)
    (setup : s.phase ≠ .setup) (on : ∀ w, s.phase ≠ .over w) :
    ∃ m s', step b true s m = some s' := by
  have good := reachable_good h r
  cases e : s.phase with
  | setup => exact absurd e setup
  | over w => exact absurd e (on w)
  | preRoll => exact ⟨.roll 1 1, _, by simp [step, e]; rfl⟩
  | main => exact ⟨.endTurn, _, by simp [step, e]; rfl⟩
  | discard =>
    obtain ⟨⟨p, due⟩, enough⟩ := good.payable e
    have := enough p
    have card : ∃ c, 1 ≤ s.hand p c := by
      apply Classical.byContradiction
      intro none
      have no : ∀ c, ¬ 1 ≤ s.hand p c := fun c k => none ⟨c, k⟩
      have a := no 0; have b := no 1; have c := no 2; have d := no 3; have f := no 4
      unfold size at this; omega
    obtain ⟨c, hc⟩ := card
    exact ⟨.discard p c, _, by simp only [step]; rw [ite_eq_left ⟨e, due, hc⟩]⟩
  | rob early =>
    obtain ⟨t, v, c, k⟩ := can_rob b good.cards
    exact ⟨.rob t v c, _, by simp only [step, e]; rw [ite_eq_left k]⟩

/-! ### The promises are not empty, and the old rule broke one -/

def fresh : State where
  seats := 4
  turn := 0
  phase := .preRoll
  robber := 0
  hand _ _ := 0
  bank _ := 19
  building _ := none
  road _ := none
  bonus _ := 0
  owes _ := 0

/-- There is a position to start from, so the theorems above say something. -/
theorem fresh_good : Good fresh :=
  ⟨⟨by decide, by decide, by decide⟩, by show points fresh 0 < winning; decide,
    fun e => by cases e⟩

/-- Player 0 is about to end their turn. Player 1 has four cities and the
longest road, which is ten points. -/
def waiting : State :=
  { fresh with
    phase := .main
    building := fun v => if v.val < 4 then some (1, true) else none
    bonus := fun p => if p = 1 then 2 else 0 }

/-- Before the third revision, a turn could begin with ten points and no win. -/
theorem old_rule_missed_a_win (b : Board) :
    ∃ s, step b false waiting .endTurn = some s ∧ 10 ≤ points s s.turn ∧ s.phase = .preRoll :=
  ⟨_, rfl, by decide, rfl⟩

/-- The rule as it is now gives player 1 the game. -/
theorem new_rule_gives_it (b : Board) :
    ∃ s, step b true waiting .endTurn = some s ∧ s.phase = .over 1 :=
  ⟨_, rfl, by decide⟩

end Carranta
