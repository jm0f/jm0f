import Carranta.Island
/-
The longest road, by trying every route, and a proof that it is the longest.

The engine works this out with a good deal of cleverness, because it is asked
all the time. This is the plain version: follow every road that has not been
used yet and keep the best. What a route *is* gets said separately, by `Route`,
and the two theorems at the end tie them together.
-/
namespace Carranta

abbrev Player := Fin 4

/-- The largest number in a list, or 0. -/
def best (l : List Nat) : Nat := l.foldr max 0

/-- An opponent has built here, so a route may end but not pass. -/
def blocked (owner : Vertex → Option Player) (p : Player) (v : Vertex) : Bool :=
  match owner v with
  | some q => q != p
  | none => false

/-- A route from `v` along `p`'s roads, using none twice and none of `used`. -/
def Route (road : Edge → Option Player) (owner : Vertex → Option Player) (p : Player) :
    Vertex → List Edge → List Edge → Prop
  | _, _, [] => True
  | v, used, e :: rest =>
    road e = some p ∧ touches e v = true ∧ e ∉ used
      ∧ (rest = [] ∨ blocked owner p (other e v) = false)
      ∧ Route road owner p (other e v) (e :: used) rest

/-- The most roads that can still be added from `v`. -/
def reach (owner : Vertex → Option Player) (p : Player) (mine : List Edge) :
    Nat → Vertex → List Edge → Nat
  | 0, _, _ => 0
  | n + 1, v, used =>
    best (mine.map fun e =>
      if touches e v = true ∧ e ∉ used then
        1 + (if blocked owner p (other e v) then 0
             else reach owner p mine n (other e v) (e :: used))
      else 0)

def longest (road : Edge → Option Player) (owner : Vertex → Option Player) (p : Player) : Nat :=
  let mine := allEdges.filter fun e => road e == some p
  best (allVertices.map fun v => reach owner p mine 72 v [])

/-! ### It is a route, and no route is longer -/

theorem le_best {l : List Nat} {n : Nat} (h : n ∈ l) : n ≤ best l := by
  induction l with
  | nil => cases h
  | cons a t ih =>
    simp only [best, List.foldr_cons]
    cases h with
    | head => exact Nat.le_max_left ..
    | tail _ h => exact Nat.le_trans (ih h) (Nat.le_max_right ..)

theorem best_mem (l : List Nat) : best l = 0 ∨ best l ∈ l := by
  induction l with
  | nil => exact .inl rfl
  | cons a t ih =>
    have e : best (a :: t) = max a (best t) := rfl
    rw [e]
    by_cases c : best t ≤ a
    · rw [Nat.max_eq_left c]; exact .inr (.head _)
    · rw [Nat.max_eq_right (by omega)]
      rcases ih with h | h
      · exact .inl h
      · exact .inr (.tail _ h)

section
variable {road : Edge → Option Player} {owner : Vertex → Option Player} {p : Player}

theorem mem_mine {e : Edge} : e ∈ allEdges.filter (fun e => road e == some p) ↔ road e = some p := by
  simp [allEdges, List.mem_filter, List.mem_finRange]

theorem reach_ge (n : Nat) (v : Vertex) (used es : List Edge)
    (r : Route road owner p v used es) (l : es.length ≤ n) :
    es.length ≤ reach owner p (allEdges.filter fun e => road e == some p) n v used := by
  induction n generalizing v used es with
  | zero => omega
  | succ n ih =>
    cases es with
    | nil => exact Nat.zero_le _
    | cons e rest =>
      obtain ⟨mine, at', new, pass, more⟩ := r
      refine Nat.le_trans ?_ (le_best (List.mem_map.2 ⟨e, mem_mine.2 mine, rfl⟩))
      rw [ite_eq_left ⟨at', new⟩]
      simp only [List.length_cons] at l ⊢
      rcases pass with rfl | open'
      · simp
      · have := ih (other e v) (e :: used) rest more (by omega)
        simp only [open', Bool.false_eq_true, ite_false]; omega

theorem reach_is (n : Nat) (v : Vertex) (used : List Edge) :
    ∃ es, Route road owner p v used es
      ∧ es.length = reach owner p (allEdges.filter fun e => road e == some p) n v used := by
  induction n generalizing v used with
  | zero => exact ⟨[], trivial, rfl⟩
  | succ n ih =>
    rcases best_mem ((allEdges.filter fun e => road e == some p).map fun e =>
      if touches e v = true ∧ e ∉ used then
        1 + (if blocked owner p (other e v) then 0
             else reach owner p (allEdges.filter fun e => road e == some p) n (other e v) (e :: used))
      else 0) with h | h
    · exact ⟨[], trivial, h.symm⟩
    · obtain ⟨e, mine, value⟩ := List.mem_map.1 h
      rw [reach, ← value]
      by_cases c : touches e v = true ∧ e ∉ used
      · rw [ite_eq_left c]
        cases b : blocked owner p (other e v)
        · obtain ⟨es, r, l⟩ := ih (other e v) (e :: used)
          refine ⟨e :: es, ⟨mem_mine.1 mine, c.1, c.2, .inr b, r⟩, ?_⟩
          simp [l]; omega
        · exact ⟨[e], ⟨mem_mine.1 mine, c.1, c.2, .inl rfl, trivial⟩, by simp⟩
      · rw [ite_eq_right c]; exact ⟨[], trivial, rfl⟩

theorem route_fresh (v : Vertex) (used es : List Edge) (r : Route road owner p v used es) :
    es.Nodup ∧ ∀ e ∈ es, e ∉ used := by
  induction es generalizing v used with
  | nil => exact ⟨.nil, fun _ h => by cases h⟩
  | cons e rest ih =>
    obtain ⟨_, _, new, _, more⟩ := r
    obtain ⟨nd, off⟩ := ih _ _ more
    refine ⟨List.nodup_cons.2 ⟨fun h => off e h (.head _), nd⟩, ?_⟩
    intro f hf
    cases hf with
    | head => exact new
    | tail _ hf => exact fun h => off f hf (.tail _ h)

theorem nodup_length {l m : List Edge} (nd : l.Nodup) (sub : ∀ e ∈ l, e ∈ m) :
    l.length ≤ m.length := by
  induction l generalizing m with
  | nil => exact Nat.zero_le _
  | cons a t ih =>
    obtain ⟨na, nt⟩ := List.nodup_cons.1 nd
    have ha := sub a (.head _)
    have := ih (m := m.erase a) nt fun e he =>
      (List.mem_erase_of_ne fun (c : e = a) => na (c ▸ he)).2 (sub e (.tail _ he))
    have k := List.length_erase_of_mem ha
    have : 0 < m.length := List.length_pos_of_mem ha
    simp only [List.length_cons]; omega

/-- **Some route is as long as `longest` says.** -/
theorem longest_is_route :
    ∃ v es, Route road owner p v [] es ∧ es.length = longest road owner p := by
  rcases best_mem (allVertices.map fun v =>
    reach owner p (allEdges.filter fun e => road e == some p) 72 v []) with h | h
  · exact ⟨0, [], trivial, h.symm⟩
  · obtain ⟨v, _, value⟩ := List.mem_map.1 h
    obtain ⟨es, r, l⟩ := reach_is (road := road) (owner := owner) (p := p) 72 v []
    exact ⟨v, es, r, l.trans value⟩

/-- **And no route is longer.** -/
theorem no_longer_route {v : Vertex} {es : List Edge} (r : Route road owner p v [] es) :
    es.length ≤ longest road owner p := by
  have short : es.length ≤ 72 := by
    have := nodup_length (route_fresh _ _ _ r).1 (m := allEdges)
      fun e _ => List.mem_finRange e
    simpa [allEdges] using this
  exact Nat.le_trans (reach_ge 72 v [] es r short)
    (le_best (List.mem_map.2 ⟨v, List.mem_finRange v, rfl⟩))

end
end Carranta
