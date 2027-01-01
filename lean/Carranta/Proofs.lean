import Carranta.Rules
/-
What is true of every game played by `Carranta.step`, from the empty board on,
however long it lasts and whatever the dice do.

`Good` is everything that has to hold for the argument to go round: if a
position is good and a move is allowed, the next position is good as well. What
follows from it is in `Statements.lean`.
-/
namespace Carranta

/-- Nineteen of each resource, all of them somewhere, and nobody in debt. -/
structure Cards (bank : Res → Int) (hand : Player → Res → Int) : Prop where
  total : ∀ r, bank r + sum4 (fun p => hand p r) = 19
  hand : ∀ p r, 0 ≤ hand p r
  bank : ∀ r, 0 ≤ bank r

def add4 (f : Player → Nat) : Nat := f 0 + f 1 + f 2 + f 3

/-- Fourteen militia and five points, in the deck, in hands or played, and no
more cards bought this turn than held. -/
structure Deck (deck : List Card) (held fresh : Player → Card → Nat) (militia : Player → Nat) :
    Prop where
  militia : deck.count 0 + add4 (fun p => held p 0) + add4 militia = 14
  points : deck.count 1 + add4 (fun p => held p 1) = 5
  fresh : ∀ p c, fresh p c ≤ held p c

/-- Whoever holds an award has earned it. -/
structure Awards (len militia : Player → Nat) (holdsRoad holdsArmy : Option Player) : Prop where
  road : ∀ p, holdsRoad = some p → 5 ≤ len p ∧ ∀ q, len q ≤ len p
  army : ∀ p, holdsArmy = some p → 3 ≤ militia p ∧ ∀ q, militia q ≤ militia p
  noArmy : holdsArmy = none → ∀ q, militia q < 3

def buildings (building : Vertex → Option (Player × Bool)) : Nat :=
  (allVertices.map fun v => if (building v).isSome then 1 else 0).sum

/-- Before the game starts: few buildings, few points, and no road away from a
building. -/
structure Setup (s : State) (most : Nat) (cap : Player → Nat) : Prop where
  few : buildings s.building ≤ most
  cap : ∀ p, points s p ≤ cap p
  near : ∀ e, s.road e ≠ none → ∃ v, touches e v = true ∧ s.building v ≠ none
  unheld : s.longestRoad = none

/-- What goes with each part of the game. In the main part, the player whose
turn it is has fewer than ten points, or the game would be over. -/
def Phased (s : State) : Prop :=
  match s.phase with
  | .setupSettle false =>
    Setup s s.turn.val (fun p => if p < s.turn then 1 else 0) ∧ ∀ r, s.bank r = 19
  | .setupRoad false v =>
    Setup s (s.turn.val + 1) (fun p => if p ≤ s.turn then 1 else 0) ∧ (∀ r, s.bank r = 19)
      ∧ s.building v ≠ none ∧ ∀ e, touches e v = true → s.road e = none
  | .setupSettle true =>
    Setup s (7 - s.turn.val) (fun p => if p ≤ s.turn then 1 else 2)
      ∧ ∀ r, 3 * (s.turn.val + 1 : Int) ≤ s.bank r
  | .setupRoad true v =>
    Setup s (8 - s.turn.val) (fun p => if p < s.turn then 1 else 2)
      ∧ (∀ r, 3 * (s.turn.val : Int) ≤ s.bank r)
      ∧ s.building v ≠ none ∧ ∀ e, touches e v = true → s.road e = none
  | .discard =>
    points s s.turn < winning ∧ (∃ p, 0 < s.owes p) ∧ ∀ p, (s.owes p : Int) ≤ size s p
  | .over w => w = s.turn ∧ winning ≤ points s w
  | _ => points s s.turn < winning

structure Sound (s : State) : Prop where
  cards : Cards s.bank s.hand
  deck : Deck s.deck s.held s.fresh s.militia
  awards : Awards (longest s.road (ownerOf s.building)) s.militia s.longestRoad s.largestMilitia

structure Good (s : State) : Prop where
  sound : Sound s
  phased : Phased s

/-! ### Cards -/

theorem four (p : Player) : p = 0 ∨ p = 1 ∨ p = 2 ∨ p = 3 := by
  revert p; decide

theorem five (r : Res) : r = 0 ∨ r = 1 ∨ r = 2 ∨ r = 3 ∨ r = 4 := by
  revert r; decide

theorem exchange_cards {s : State} {p : Player} {give take : Res → Int}
    (h : Cards s.bank s.hand)
    (g0 : ∀ r, 0 ≤ give r) (g : ∀ r, give r ≤ s.hand p r)
    (t0 : ∀ r, 0 ≤ take r) (t : ∀ r, take r ≤ s.bank r) :
    Cards (exchange s p give take).bank (exchange s p give take).hand where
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

theorem nothing_le {f : Res → Int} (h : ∀ r, 0 ≤ f r) : ∀ r, nothing r ≤ f r := h

theorem one_nonneg (c r : Res) : 0 ≤ one c r := by unfold one; split <;> decide

theorem one_le {f : Res → Int} {c : Res} (h : ∀ r, 0 ≤ f r) (k : 1 ≤ f c) :
    ∀ r, one c r ≤ f r := by
  intro r; unfold one; split
  · next e => rw [e]; exact k
  · exact h r

theorem pay_cards {s : State} {p : Player} {cost : Res → Int} (h : Cards s.bank s.hand)
    (c0 : ∀ r, 0 ≤ cost r) (c : canPay s p cost) :
    Cards (exchange s p cost nothing).bank (exchange s p cost nothing).hand :=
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

theorem produce_cards {b : Board} {s : State} {n : Nat} (h : Cards s.bank s.hand) :
    Cards (produce b s n).bank (produce b s n).hand where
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

theorem steal_cards {s : State} {p v : Player} {c : Res} (h : Cards s.bank s.hand) (ne : v ≠ p)
    (has : 1 ≤ s.hand v c) : Cards (steal s p v c).bank (steal s p v c).hand where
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

theorem taken_cards {s : State} {h : Hex} {v : Option Player} {c : Option Res}
    (k : Cards s.bank s.hand) (r : robbery s h v c) :
    Cards (taken s v c).bank (taken s v c).hand := by
  cases v <;> cases c <;> try exact k
  have ne := r.1
  simp only [stands, Bool.and_eq_true, bne_iff_ne] at ne
  exact steal_cards k ne.1 r.2

theorem swap_cards {s : State} {o : Offer} {p : Player} (h : Cards s.bank s.hand)
    (ne : p ≠ o.by_) (g : holds s o.by_ o.give) (w : holds s p o.want) :
    Cards (swap s o p).bank (swap s o p).hand where
  total r := by
    have := h.total r
    obtain ⟨q, to, give, want⟩ := o
    rcases four p with rfl | rfl | rfl | rfl <;> rcases four q with rfl | rfl | rfl | rfl <;>
      first | exact absurd rfl ne | (simp [swap, sum4] at *; omega)
  hand q r := by
    have := h.hand q r; have a := g r; have c := w r
    simp only [swap]
    split
    · next e => subst e; omega
    · split
      · next e => subst e; omega
      · omega
  bank := h.bank

theorem monopoly_cards {s : State} {c : Res} (h : Cards s.bank s.hand) :
    Cards (monopoly s c).bank (monopoly s c).hand where
  total r := by
    have := h.total r
    by_cases e : r = c
    · rcases four s.turn with t | t | t | t <;> simp [monopoly, sum4, e, t] at * <;> omega
    · simpa [monopoly, e] using this
  hand q r := by
    have a := h.hand 0 r; have b := h.hand 1 r; have d := h.hand 2 r; have f := h.hand 3 r
    have := h.hand q r
    simp only [monopoly, sum4]
    split
    · split <;> omega
    · omega
  bank := h.bank

theorem grab_cards {s : State} {r : Res} (h : Cards s.bank s.hand) :
    Cards (grab s r).bank (grab s r).hand := by
  unfold grab; split
  · next k =>
    exact exchange_cards h (fun _ => Int.le_refl 0) (nothing_le (h.hand _)) (one_nonneg r)
      (one_le h.bank k)
  · exact h

theorem rate_nonneg (b : Board) (s : State) (p : Player) (r : Res) : 0 ≤ rate b s p r := by
  unfold rate; split
  · decide
  · split <;> decide

/-! ### Development cards -/

theorem add4_bump (f : Player → Nat) (p : Player) :
    add4 (fun q => if q = p then f q + 1 else f q) = add4 f + 1 := by
  rcases four p with rfl | rfl | rfl | rfl <;> simp [add4] <;> omega

theorem add4_drop (f : Player → Nat) (p : Player) (h : 0 < f p) :
    add4 (fun q => if q = p then f q - 1 else f q) + 1 = add4 f := by
  rcases four p with rfl | rfl | rfl | rfl <;> simp [add4] <;> omega

theorem tally (c d : Card) (l : List Card) :
    (c :: l).count d = l.count d + if d = c then 1 else 0 := by
  rw [List.count_cons]
  by_cases e : d = c
  · simp [e]
  · have : c ≠ d := fun h => e h.symm
    simp [e, this]

theorem spend_held (s : State) (c d : Card) :
    (fun q => (spend s c).held q d)
      = if d = c then (fun q => if q = s.turn then s.held q d - 1 else s.held q d)
        else fun q => s.held q d := by
  funext q; by_cases e : d = c <;> simp [spend, e]

theorem spend_fresh {s : State} {c : Card} (h : ∀ p d, s.fresh p d ≤ s.held p d)
    (k : s.fresh s.turn c < s.held s.turn c) : ∀ p d, s.fresh p d ≤ (spend s c).held p d := by
  intro p d
  have := h p d
  simp only [spend]; split
  · next e => obtain ⟨rfl, rfl⟩ := e; omega
  · exact this

/-- Playing a card that is neither militia nor a point. -/
theorem spend_deck {s : State} {c : Card} (h : Deck s.deck s.held s.fresh s.militia)
    (k : s.fresh s.turn c < s.held s.turn c) (n0 : c ≠ 0) (n1 : c ≠ 1) :
    Deck s.deck (spend s c).held s.fresh s.militia where
  militia := by
    have := h.militia; rw [spend_held, ite_eq_right (fun e => n0 e.symm)]; exact this
  points := by
    have := h.points; rw [spend_held, ite_eq_right (fun e => n1 e.symm)]; exact this
  fresh := spend_fresh h.fresh k

/-! ### The two awards -/

theorem mem_players (p : Player) : p ∈ players := List.mem_finRange p

theorem only_eq {f : Player → Nat} {n : Nat} {p : Player} (h : only f n = some p) : f p = n := by
  unfold only at h
  split at h
  · next q e =>
    cases h
    have : p ∈ players.filter fun p => f p == n := by rw [e]; exact .head _
    simpa using (List.mem_filter.1 this).2
  · cases h

theorem awardRoad_right {len : Player → Nat} {old : Option Player} {p : Player}
    (h : awardRoad len old = some p) : 5 ≤ len p ∧ ∀ q, len q ≤ len p := by
  have top : ∀ q, len q ≤ best (players.map len) :=
    fun q => le_best (List.mem_map.2 ⟨q, mem_players q, rfl⟩)
  have at' : ¬ best (players.map len) < 5 ∧ len p = best (players.map len) := by
    unfold awardRoad at h; dsimp only at h
    split at h
    · cases h
    · next c =>
      refine ⟨c, ?_⟩
      split at h
      · split at h
        · next e => cases h; exact e
        · exact only_eq h
      · exact only_eq h
  refine ⟨by omega, fun q => ?_⟩
  rw [at'.2]; exact top q

theorem updateRoad_awards {s : State} {len : Player → Nat} {old : Option Player}
    (h : Awards len s.militia old s.largestMilitia) :
    Awards (longest (updateRoad s).road (ownerOf (updateRoad s).building)) (updateRoad s).militia
      (updateRoad s).longestRoad (updateRoad s).largestMilitia :=
  ⟨fun _ e => awardRoad_right e, h.army, h.noArmy⟩

theorem awardMilitia_right {m : Player → Nat} {p : Player} {old : Option Player}
    (h : ∀ q, old = some q → 3 ≤ m q ∧ ∀ r, m r ≤ m q) (no : old = none → ∀ q, m q < 3) :
    let n := fun q => if q = p then m q + 1 else m q
    (∀ q, awardMilitia n p old = some q → 3 ≤ n q ∧ ∀ r, n r ≤ n q)
      ∧ (awardMilitia n p old = none → ∀ q, n q < 3) := by
  intro n
  have np : n p = m p + 1 := by simp [n]
  have nq : ∀ q, q ≠ p → n q = m q := fun q e => by simp [n, e]
  have up : ∀ q, m q ≤ n q := fun q => by simp only [n]; split <;> omega
  unfold awardMilitia
  by_cases c : 3 ≤ n p ∧ ∀ q, q ≠ p → n q < n p
  · rw [ite_eq_left c]
    refine ⟨fun q e => ?_, fun e => by cases e⟩
    cases e
    refine ⟨c.1, fun r => ?_⟩
    by_cases e : r = p
    · rw [e]; exact Nat.le_refl _
    · exact Nat.le_of_lt (c.2 r e)
  · rw [ite_eq_right c]
    -- Somebody else has as many as `p` has now, or `p` has too few.
    have short : n p < 3 ∨ ∃ q, q ≠ p ∧ n p ≤ m q := by
      by_cases t : 3 ≤ n p
      · refine .inr (Classical.byContradiction fun none => c ⟨t, fun q e => ?_⟩)
        rw [nq q e]
        exact Nat.lt_of_not_le fun k => none ⟨q, e, k⟩
      · exact .inl (by omega)
    constructor
    · intro q e
      obtain ⟨three, most⟩ := h q e
      have := up q
      refine ⟨by omega, fun r => ?_⟩
      by_cases e : r = p
      · subst e
        rcases short with t | ⟨x, _, t⟩
        · omega
        · have := most x; omega
      · rw [nq r e]; have := most r; omega
    · intro e q
      have few := no e
      by_cases e : q = p
      · subst e
        rcases short with t | ⟨x, _, t⟩
        · exact t
        · have := few x; omega
      · rw [nq q e]; exact few q

/-! ### Winning -/

/-- The parts of a turn where nothing is pending. -/
def Ordinary : Phase → Prop
  | .preRoll | .main | .rob => True
  | _ => False

theorem ordinary_open {s : State} (o : Ordinary s.phase) (h : Phased s) :
    points s s.turn < winning := by
  unfold Phased at h
  cases e : s.phase <;> simp only [e] at h o <;> first | exact h | exact o.elim

theorem open_phased {s : State} (o : Ordinary s.phase) (h : points s s.turn < winning) :
    Phased s := by
  unfold Phased
  cases e : s.phase <;> simp only [e] at o ⊢ <;> first | exact h | exact o.elim

theorem claim_sound {s : State} (h : Sound s) : Sound (claim s) := by
  unfold claim; split
  · exact ⟨h.cards, h.deck, h.awards⟩
  · exact h

/-- Whenever the claim is checked, it settles who has won. -/
theorem claim_good {s : State} (h : Sound s) (o : Ordinary s.phase) : Good (claim s) := by
  refine ⟨claim_sound h, ?_⟩
  unfold claim; split
  · next won => exact ⟨rfl, won⟩
  · next lost => exact open_phased o (by omega)

/-! ### Owing cards -/

theorem after_good {s : State} (k : Sound s) (o : points s s.turn < winning)
    (h : ∀ p, (s.owes p : Int) ≤ size s p) : Good (afterDiscards s) := by
  refine ⟨⟨k.cards, k.deck, k.awards⟩, ?_⟩
  by_cases c : ∃ p, 0 < s.owes p
  · have e : afterDiscards s = { s with phase := .discard } := by simp [afterDiscards, c]
    rw [e]; exact ⟨o, c, h⟩
  · have e : afterDiscards s = { s with phase := .rob } := by simp [afterDiscards, c]
    rw [e]; exact o

theorem half_le {s : State} (h : Cards s.bank s.hand) (p : Player) : (half s p : Int) ≤ size s p := by
  have := h.hand p
  have a := this 0; have b := this 1; have c := this 2; have d := this 3; have e := this 4
  unfold half size; split <;> omega

/-- Giving up one card makes the hand one smaller, and no other. -/
theorem discard_size (s : State) (p q : Player) (r : Res) :
    size (exchange s p (one r) nothing) q = if q = p then size s q - 1 else size s q := by
  by_cases e : q = p
  · rcases five r with rfl | rfl | rfl | rfl | rfl <;>
      simp [size, exchange, nothing, one, e] <;> omega
  · simp [size, exchange, e]

/-! ### Changing one place on the board -/

theorem sum_bump {α} {l : List α} (nd : l.Nodup) (v : α) (f g : α → Nat)
    (same : ∀ w, w ≠ v → g w = f w) : (l.map g).sum ≤ (l.map f).sum + g v := by
  induction l with
  | nil => simp
  | cons a t ih =>
    obtain ⟨na, nt⟩ := List.nodup_cons.1 nd
    simp only [List.map_cons, List.sum_cons]
    by_cases e : a = v
    · subst e
      have : t.map g = t.map f :=
        List.map_congr_left fun w hw => same w fun c => na (c ▸ hw)
      rw [this]; omega
    · rw [same a e]; have := ih nt; omega

theorem vertices_nodup : allVertices.Nodup := List.nodup_finRange 54

/-- `p` builds a settlement at `v`. -/
def withSettlement (f : Vertex → Option (Player × Bool)) (p : Player) (v : Vertex) :
    Vertex → Option (Player × Bool) :=
  fun w => if w = v then some (p, false) else f w

theorem settle_buildings (f : Vertex → Option (Player × Bool)) (p v) :
    buildings (withSettlement f p v) ≤ buildings f + 1 := by
  have := sum_bump vertices_nodup v (fun v => if (f v).isSome then 1 else 0)
    (fun w => if (withSettlement f p v w).isSome then 1 else 0)
    (fun w e => by simp [withSettlement, e])
  simpa [withSettlement, buildings] using this

theorem settle_built (f : Vertex → Option (Player × Bool)) (p v) (q : Player) :
    built (withSettlement f p v) q ≤ built f q + if q = p then 1 else 0 := by
  have := sum_bump vertices_nodup v (fun v => worth q (f v))
    (fun w => worth q (withSettlement f p v w)) (fun w e => by simp [withSettlement, e])
  refine Nat.le_trans this (Nat.add_le_add_left ?_ _)
  simp only [withSettlement, ite_true, worth]
  by_cases e : p = q <;> simp [e, eq_comm] <;> omega

/-- A city belongs to whoever owned the settlement, so no road is cut. -/
theorem city_owner {f : Vertex → Option (Player × Bool)} {p : Player} {v : Vertex}
    (h : f v = some (p, false)) :
    ownerOf (fun w => if w = v then some (p, true) else f w) = ownerOf f := by
  funext w; unfold ownerOf
  by_cases e : w = v <;> simp [e, h]

/-! ### Setup -/

theorem touch_ends {e : Edge} {v : Vertex} (h : touches e v = true) :
    (ends e).1 = v ∨ (ends e).2 = v := by
  simpa [touches] using h

/-- Next to an empty corner with no neighbours there is no road yet. -/
theorem spaced_bare {s : State} {most cap v} (h : Setup s most cap)
    (k : spaced s.building v = true) (e : Edge) (t : touches e v = true) : s.road e = none := by
  apply Classical.byContradiction
  intro some
  obtain ⟨w, tw, hw⟩ := h.near e some
  simp only [spaced, Bool.and_eq_true, List.all_eq_true] at k
  have := k.2 e (List.mem_finRange e)
  simp only [t, Bool.not_true, Bool.false_or, Bool.and_eq_true, Option.isNone_iff_eq_none] at this
  rcases touch_ends tw with rfl | rfl
  · exact hw this.1
  · exact hw this.2

theorem around_le (b : Board) (v : Vertex) (r : Res) : around b v r ≤ 3 := by
  have three : ∀ v : Vertex, allHexes.countP (fun h => corner h v) ≤ 3 := by decide +kernel
  refine Nat.le_trans (List.countP_mono_left fun h _ k => ?_) (three v)
  simp only [Bool.and_eq_true] at k; exact k.1

/-! ### Every move keeps the promises -/

theorem step_allowed {b a s m s'} (e : step b a s m = some s') :
    allowed b s m ∧ result b a s m = s' := by
  unfold step at e; split at e
  · next h => cases e; exact ⟨h, rfl⟩
  · cases e

theorem unheld_awards {len len' m : Player → Nat} {r a : Option Player} (h : Awards len m r a)
    (n : r = none) : Awards len' m r a :=
  ⟨fun _ e => (by rw [n] at e; cases e), h.army, h.noArmy⟩

theorem setup_weaken {t : State} {m m' : Nat} {c c' : Player → Nat} (k : Setup t m c)
    (a : m ≤ m') (b : ∀ p, c p ≤ c' p) : Setup t m' c' :=
  ⟨Nat.le_trans k.few a, fun p => Nat.le_trans (k.cap p) (b p), k.near, k.unheld⟩

theorem setup_settle {s t : State} {most : Nat} {cap : Player → Nat} {v : Vertex}
    (k : Setup s most cap) (hb : t.building = withSettlement s.building s.turn v)
    (hr : t.road = s.road) (hl : t.longestRoad = s.longestRoad)
    (hm : t.largestMilitia = s.largestMilitia) (hh : t.held = s.held) :
    Setup t (most + 1) (fun p => cap p + if p = s.turn then 1 else 0) := by
  refine ⟨?_, fun p => ?_, fun e he => ?_, by rw [hl]; exact k.unheld⟩
  · rw [hb]; have := settle_buildings s.building s.turn v; have := k.few; omega
  · have a := settle_built s.building s.turn v p
    have := k.cap p
    unfold points at *; rw [hb, hl, hm, hh]; omega
  · rw [hr] at he
    obtain ⟨w, tw, hw⟩ := k.near e he
    refine ⟨w, tw, ?_⟩
    rw [hb]; unfold withSettlement; split
    · exact fun c => by cases c
    · exact hw

theorem firstSettle_good {b : Board} {s : State} {v : Vertex} (h : Good s)
    (c : allowed b s (.firstSettle v)) : Good (result b true s (.firstSettle v)) := by
  obtain ⟨⟨cards, deck, awards⟩, ph⟩ := h
  obtain ⟨when', free⟩ := c
  have at' : withSettlement s.building s.turn v v ≠ none := by simp [withSettlement]
  rcases when' with e | e <;> simp only [Phased, e] at ph
  · have n : (s.phase == .setupSettle true) = false := by rw [e]; rfl
    unfold result; simp only [n, Bool.false_eq_true, ite_false]
    refine ⟨⟨cards, deck, unheld_awards awards ph.1.unheld⟩, ?_, ph.2, at',
      fun e t => spaced_bare ph.1 free e t⟩
    refine setup_weaken (setup_settle ph.1 rfl rfl rfl rfl rfl) (Nat.le_refl _) fun p => ?_
    have : p = s.turn ↔ p.val = s.turn.val := Fin.ext_iff
    simp only [Fin.lt_def, Fin.le_def, this]; split <;> split <;> split <;> omega
  · have n : (s.phase == .setupSettle true) = true := by rw [e]; rfl
    unfold result; simp only [n, ite_true]
    have few := around_le b v
    refine ⟨⟨?_, deck, unheld_awards awards ph.1.unheld⟩, ?_, ?_, at',
      fun e t => spaced_bare ph.1 free e t⟩
    · refine exchange_cards cards (fun _ => Int.le_refl 0) (nothing_le (cards.hand _))
        (fun r => Int.natCast_nonneg _) fun r => ?_
      have := few r; have := ph.2 r; omega
    · refine setup_weaken (setup_settle ph.1 rfl rfl rfl rfl rfl) ?_ fun p => ?_
      · show 7 - s.turn.val + 1 ≤ 8 - s.turn.val; omega
      · have : p = s.turn ↔ p.val = s.turn.val := Fin.ext_iff
        show _ ≤ if p < s.turn then 1 else 2
        simp only [Fin.lt_def, Fin.le_def, this]; split <;> split <;> split <;> omega
    · intro r
      have := few r; have := ph.2 r
      show 3 * (s.turn.val : Int) ≤ s.bank r + nothing r - (around b v r : Int)
      simp only [nothing]; omega

/-- The road goes next to the building, so none leads away from one. -/
theorem setup_road {s t : State} {most : Nat} {cap : Player → Nat} {v : Vertex} {e : Edge}
    (k : Setup s most cap) (bv : s.building v ≠ none) (tv : touches e v = true)
    (hb : t.building = s.building)
    (hr : t.road = fun f => if f = e then some s.turn else s.road f)
    (hl : t.longestRoad = s.longestRoad)
    (hm : t.largestMilitia = s.largestMilitia) (hh : t.held = s.held) : Setup t most cap := by
  refine ⟨by rw [hb]; exact k.few, fun p => ?_, fun f hf => ?_, by rw [hl]; exact k.unheld⟩
  · have := k.cap p
    unfold points at *; rw [hb, hl, hm, hh]; exact this
  · rw [hb]
    by_cases c : f = e
    · subst c; exact ⟨v, tv, bv⟩
    · rw [hr] at hf; simp only [c, ite_false] at hf; exact k.near f hf

theorem firstRoad_good {b : Board} {s : State} {e : Edge} (h : Good s)
    (c : allowed b s (.firstRoad e)) : Good (result b true s (.firstRoad e)) := by
  obtain ⟨⟨cards, deck, awards⟩, ph⟩ := h
  obtain ⟨near, _⟩ := c
  unfold besideNew at near
  split at near
  · next second v e' =>
    cases second <;> simp only [Phased, e'] at ph <;> unfold result <;> simp only [e', afterRoad]
    · obtain ⟨k, full, bv, _⟩ := ph
      split
      · next more =>
        have n : (next b s.turn).val = s.turn.val + 1 := by simp [next, more]
        refine ⟨⟨cards, deck, unheld_awards awards k.unheld⟩, ?_, full⟩
        refine setup_weaken (setup_road k bv near rfl rfl rfl rfl rfl) ?_ fun p => ?_
        · show _ ≤ (next b s.turn).val; omega
        · show _ ≤ if p < next b s.turn then 1 else 0
          simp only [Fin.lt_def, Fin.le_def, n]; split <;> split <;> omega
      · refine ⟨⟨cards, deck, unheld_awards awards k.unheld⟩, ?_, ?_⟩
        · refine setup_weaken (setup_road k bv near rfl rfl rfl rfl rfl) ?_ fun p => ?_
          · show _ ≤ 7 - s.turn.val; omega
          · show _ ≤ if p ≤ s.turn then 1 else 2
            split <;> omega
        · intro r; show 3 * (s.turn.val + 1 : Int) ≤ s.bank r
          rw [full r]; omega
    · obtain ⟨k, stock, bv, _⟩ := ph
      split
      · refine ⟨⟨cards, deck, unheld_awards awards k.unheld⟩, ?_⟩
        have := (setup_road (t := { s with
          road := fun f => if f = e then some s.turn else s.road f, phase := .preRoll })
          k bv near rfl rfl rfl rfl rfl).cap s.turn
        refine open_phased trivial (Nat.lt_of_le_of_lt this ?_)
        simp only [winning]; split <;> omega
      · next nz =>
        have pos : 0 < s.turn.val := Nat.pos_of_ne_zero fun z => nz (Fin.ext z)
        refine ⟨⟨cards, deck, unheld_awards awards k.unheld⟩, ?_, ?_⟩
        · refine setup_weaken (setup_road k bv near rfl rfl rfl rfl rfl) ?_ fun p => ?_
          · show _ ≤ 7 - (s.turn.val - 1); omega
          · show _ ≤ if p ≤ (⟨s.turn.val - 1, _⟩ : Player) then 1 else 2
            simp only [Fin.lt_def, Fin.le_def]; split <;> split <;> omega
        · intro r; have := stock r
          show 3 * ((s.turn.val - 1 : Nat) + 1 : Int) ≤ s.bank r; omega
  · cases near

theorem canPlay_open {s : State} {c : Card} (k : canPlay s c) : Ordinary s.phase := by
  rcases k.1 with e | e <;> rw [e] <;> trivial

/-- A card that is not worth a point leaves the points as they were. -/
theorem spend_points {s : State} {c : Card} (n1 : c ≠ 1) (p : Player) :
    points (spend s c) p = points s p := by
  have : (spend s c).held p 1 = s.held p 1 := by
    simp only [spend]; rw [ite_eq_right fun e => n1 e.2.symm]
  show _ + (spend s c).held p 1 = _
  rw [this]; rfl

theorem grab_same (s : State) (r : Res) :
    (grab s r).deck = s.deck ∧ (grab s r).held = s.held ∧ (grab s r).fresh = s.fresh
      ∧ (grab s r).militia = s.militia ∧ (grab s r).road = s.road
      ∧ (grab s r).building = s.building ∧ (grab s r).longestRoad = s.longestRoad
      ∧ (grab s r).largestMilitia = s.largestMilitia ∧ (grab s r).turn = s.turn
      ∧ (grab s r).phase = s.phase := by
  unfold grab; split <;> exact ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩

theorem grab_good {s : State} {r : Res} (h : Good s) (o : Ordinary s.phase) : Good (grab s r) := by
  obtain ⟨d, he, f, m, ro, bu, l, a, t, p⟩ := grab_same s r
  refine ⟨⟨grab_cards h.sound.cards, ?_, ?_⟩, open_phased (by rw [p]; exact o) ?_⟩
  · rw [d, he, f, m]; exact h.sound.deck
  · rw [ro, bu, m, l, a]; exact h.sound.awards
  · have := ordinary_open o h.phased
    unfold points at *; rw [bu, l, a, he, t]; exact this

theorem step_good {b : Board} {s s' : State} {m : Move} (h : Good s)
    (e : step b true s m = some s') : Good s' := by
  obtain ⟨c, rfl⟩ := step_allowed e
  clear e
  have h' := h
  obtain ⟨⟨cards, deck, awards⟩, ph⟩ := h
  cases m with
  | firstSettle v => exact firstSettle_good h' c
  | firstRoad e => exact firstRoad_good h' c
  | roll x y =>
    have o := ordinary_open (by rw [c.1]; trivial) ph
    simp only [result]; split
    · exact after_good (s := { s with owes := half s, rolled := true }) ⟨cards, deck, awards⟩ o (half_le cards)
    · exact ⟨⟨produce_cards cards, deck, awards⟩, o⟩
  | road e =>
    obtain ⟨now, _, _, pay⟩ := c
    have o : Ordinary s.phase := by
      rcases now with e | e
      · rw [e]; trivial
      · rw [e.1]; trivial
    simp only [result]; split
    · exact claim_good ⟨cards, deck, updateRoad_awards (s := { s with
        freeRoads := s.freeRoads - 1, road := _ }) awards⟩ o
    · next n =>
      exact claim_good ⟨pay_cards cards (by decide) (pay.resolve_left n), deck,
        updateRoad_awards (s := { exchange s s.turn roadCost nothing with road := _ }) awards⟩ o
  | settle v =>
    exact claim_good ⟨pay_cards cards (by decide) c.2.2.1, deck,
      updateRoad_awards (s := { exchange s s.turn settlementCost nothing with building := _ })
        awards⟩ (by show Ordinary s.phase; rw [c.1]; trivial)
  | city v =>
    refine claim_good ⟨pay_cards cards (by decide) c.2.2.1, deck, ?_⟩
      (by show Ordinary s.phase; rw [c.1]; trivial)
    show Awards (longest s.road (ownerOf fun w => if w = v then some (s.turn, true)
      else s.building w)) s.militia s.longestRoad s.largestMilitia
    rw [city_owner c.2.1]; exact awards
  | trade give take =>
    obtain ⟨p, ne, enough, stock⟩ := c
    have o : Ordinary s.phase := by rw [p]; trivial
    refine ⟨⟨exchange_cards cards ?_ ?_ (one_nonneg take) (one_le cards.bank stock), deck, awards⟩,
      open_phased o (ordinary_open (s := s) o ph)⟩
    · intro r; split
      · exact rate_nonneg ..
      · omega
    · intro r; split
      · next q => subst q; exact enough
      · exact cards.hand _ _
  | discard p r =>
    obtain ⟨now, due, has⟩ := c
    simp only [Phased, now] at ph
    refine after_good ⟨pay_cards cards (one_nonneg r) (one_le (cards.hand p) has), deck, awards⟩
      ph.1 fun q => ?_
    have old := ph.2.2 q
    show ((if q = p then s.owes q - 1 else s.owes q : Nat) : Int)
      ≤ size (exchange s p (one r) nothing) q
    rw [discard_size]
    split
    · next e => subst e; omega
    · exact old
  | rob h victim card =>
    have k := taken_cards cards c.2.2
    have same : ∀ v c, (taken s v c).deck = s.deck ∧ (taken s v c).held = s.held
        ∧ (taken s v c).fresh = s.fresh ∧ (taken s v c).militia = s.militia
        ∧ (taken s v c).road = s.road ∧ (taken s v c).building = s.building
        ∧ (taken s v c).longestRoad = s.longestRoad
        ∧ (taken s v c).largestMilitia = s.largestMilitia := by
      intro v c; cases v <;> cases c <;> exact ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩
    obtain ⟨d, he, f, m, ro, bu, l, a⟩ := same victim card
    refine claim_good ⟨k, ?_, ?_⟩ (by
      show Ordinary (if s.rolled then .main else .preRoll); split <;> trivial)
    · show Deck (taken s victim card).deck _ _ _
      rw [d, he, f, m]; exact deck
    · show Awards (longest (taken s victim card).road (ownerOf (taken s victim card).building)) _ _ _
      rw [ro, bu, m, l, a]; exact awards
  | buy =>
    obtain ⟨now, _, pay⟩ := c
    have o : Ordinary s.phase := by rw [now]; trivial
    simp only [result]
    split
    · exact h'
    · next c rest e =>
      refine claim_good ⟨pay_cards cards (by decide) pay, ?_, awards⟩ o
      have bump : ∀ d, add4 (fun q => if q = s.turn ∧ d = c then s.held q d + 1 else s.held q d)
          = add4 (fun q => s.held q d) + if d = c then 1 else 0 := by
        intro d
        by_cases e : d = c
        · simp only [e, and_true, ite_true]; exact add4_bump (fun q => s.held q c) s.turn
        · simp [e]
      obtain ⟨m, v, f⟩ := deck
      rw [e] at m v
      refine ⟨?_, ?_, ?_⟩
      · show rest.count 0 + add4 (fun q => if q = s.turn ∧ 0 = c then _ else _) + add4 s.militia = 14
        rw [bump]; rw [tally] at m; omega
      · show rest.count 1 + add4 (fun q => if q = s.turn ∧ 1 = c then _ else _) = 5
        rw [bump]; rw [tally] at v; omega
      · intro p d; have := f p d
        show (if p = s.turn ∧ d = c then _ else _) ≤ if p = s.turn ∧ d = c then _ else _
        split <;> omega
  | playMilitia =>
    obtain ⟨_, _, _, has⟩ := c
    obtain ⟨m, v, f⟩ := deck
    refine claim_good ⟨cards, ⟨?_, ?_, spend_fresh f has⟩, ?_⟩ trivial
    · have a := add4_drop (fun q => s.held q 0) s.turn (by show 0 < s.held s.turn 0; omega)
      have b := add4_bump s.militia s.turn
      show s.deck.count 0 + add4 (fun q => (spend s 0).held q 0) + add4 _ = 14
      rw [spend_held, ite_eq_left rfl, b]; omega
    · show s.deck.count 1 + add4 (fun q => (spend s 0).held q 1) = 5
      rw [spend_held, ite_eq_right (by decide)]; exact v
    · have := awardMilitia_right (p := s.turn) awards.army awards.noArmy
      exact ⟨awards.road, this.1, this.2⟩
  | playRoads =>
    have o := canPlay_open c
    exact ⟨⟨cards, spend_deck deck c.2.2.2 (by decide) (by decide), awards⟩,
      open_phased o (by
        show points (spend s 3) s.turn < winning
        rw [spend_points (by decide)]; exact ordinary_open o ph)⟩
  | playInvention x y =>
    have o := canPlay_open c
    have g : Good (spend s 4) :=
      ⟨⟨cards, spend_deck deck c.2.2.2 (by decide) (by decide), awards⟩,
        open_phased o (by
          show points (spend s 4) s.turn < winning
          rw [spend_points (by decide)]; exact ordinary_open o ph)⟩
    have g1 := grab_good (r := x) g o
    exact grab_good g1 (by rw [(grab_same _ x).2.2.2.2.2.2.2.2.2]; exact o)
  | playMonopoly r =>
    have o := canPlay_open c
    exact ⟨⟨monopoly_cards (s := spend s 2) cards,
        spend_deck deck c.2.2.2 (by decide) (by decide), awards⟩,
      open_phased o (by
        show points (spend s 2) s.turn < winning
        rw [spend_points (by decide)]; exact ordinary_open o ph)⟩
  | offer x =>
    have o : Ordinary s.phase := by rw [c.1]; trivial
    exact ⟨⟨cards, deck, awards⟩, open_phased o (ordinary_open (s := s) o ph)⟩
  | accept i p =>
    obtain ⟨now, _, x, hx, who, g, w⟩ := c
    have o : Ordinary s.phase := by rw [now]; trivial
    simp only [result, hx]
    exact ⟨⟨swap_cards cards who.1 g w, deck, awards⟩, open_phased o (ordinary_open (s := s) o ph)⟩
  | withdraw i p =>
    have o : Ordinary s.phase := by rw [c.1]; trivial
    exact ⟨⟨cards, deck, awards⟩, open_phased o (ordinary_open (s := s) o ph)⟩
  | endTurn =>
    obtain ⟨m, v, f⟩ := deck
    refine claim_good ⟨cards, ⟨m, v, fun p c => ?_⟩, awards⟩ trivial
    have := f p c
    show (if p = s.turn then 0 else s.fresh p c) ≤ s.held p c
    split <;> omega

/-! ### There is always somewhere to place a settlement -/

/-- The same corner, or next door to it. -/
def near (w v : Vertex) : Bool := w == v || allEdges.any fun e => touches e w && touches e v

theorem countP_or {α} (l : List α) (f g : α → Bool) :
    l.countP (fun x => f x || g x) ≤ l.countP f + l.countP g := by
  induction l with
  | nil => simp
  | cons a t ih => simp only [List.countP_cons]; cases f a <;> cases g a <;> simp <;> omega

/-- One building rules out four corners at most, so a few cannot rule out all. -/
theorem covered (l : List Vertex) :
    allVertices.countP (fun v => l.any fun w => near w v) ≤ 4 * l.length := by
  have four : ∀ w : Vertex, allVertices.countP (near w) ≤ 4 := by decide +kernel
  induction l with
  | nil => simp
  | cons a t ih =>
    have := countP_or allVertices (near a) fun v => t.any fun w => near w v
    have := four a
    simp only [List.any_cons, List.length_cons]; omega

theorem buildings_length (f : Vertex → Option (Player × Bool)) (l : List Vertex) :
    (l.filter fun v => (f v).isSome).length = (l.map fun v => if (f v).isSome then 1 else 0).sum := by
  induction l with
  | nil => rfl
  | cons a t ih =>
    simp only [List.filter_cons, List.map_cons, List.sum_cons]
    split <;> simp_all <;> omega

theorem room {f : Vertex → Option (Player × Bool)} (few : buildings f ≤ 7) :
    ∃ v, spaced f v = true := by
  apply Classical.byContradiction
  intro none
  have all : ∀ v ∈ allVertices,
      (((allVertices.filter fun v => (f v).isSome).any fun w => near w v) = true) := by
    intro v _
    have no : ¬ spaced f v = true := fun k => none ⟨v, k⟩
    have hit : ∀ w, (f w).isSome = true → near w v = true →
        ((allVertices.filter fun v => (f v).isSome).any fun w => near w v) = true :=
      fun w a b => List.any_eq_true.2
        ⟨w, List.mem_filter.2 ⟨List.mem_finRange w, a⟩, b⟩
    by_cases here : (f v).isSome = true
    · exact hit v here (by simp [near])
    · apply Classical.byContradiction
      intro miss
      refine no ?_
      simp only [spaced, Bool.and_eq_true, List.all_eq_true]
      refine ⟨by simpa using here, fun e he => ?_⟩
      cases t : touches e v
      · rfl
      · have side : ∀ w, touches e w = true → (f w).isNone = true := by
          intro w tw
          cases k : f w with
          | none => rfl
          | some x =>
            refine absurd (hit w (by rw [k]; rfl) ?_) miss
            simp only [near, Bool.or_eq_true, List.any_eq_true, Bool.and_eq_true]
            exact .inr ⟨e, he, tw, t⟩
        simp [side (ends e).1 (by simp [touches]), side (ends e).2 (by simp [touches])]
  have c := covered (allVertices.filter fun v => (f v).isSome)
  rw [buildings_length, List.countP_eq_length.2 all] at c
  have : allVertices.length = 54 := by decide
  unfold buildings at few; omega

end Carranta
