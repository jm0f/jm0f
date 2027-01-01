/-
The shape of the island, which is the same in every game: nineteen hexes, the
fifty-four corners where they meet, and the seventy-two edges between corners.
The numbering is the engine's, and `Check.lean` compares the tables with it.
-/
namespace Carranta

abbrev Hex := Fin 19
abbrev Vertex := Fin 54
abbrev Edge := Fin 72

def allHexes : List Hex := List.finRange 19
def allVertices : List Vertex := List.finRange 54
def allEdges : List Edge := List.finRange 72

/-- The six corners of each hex. -/
def hexCorners : List (List Nat) := [
   [0, 1, 3, 7, 9, 10], [2, 3, 5, 9, 11, 12],
   [4, 5, 6, 11, 13, 14], [7, 8, 10, 16, 18, 19],
   [9, 10, 12, 18, 20, 21], [11, 12, 14, 20, 22, 23],
   [13, 14, 15, 22, 24, 25], [16, 17, 19, 27, 28, 29],
   [18, 19, 21, 28, 30, 31], [20, 21, 23, 30, 32, 33],
   [22, 23, 25, 32, 34, 35], [24, 25, 26, 34, 36, 37],
   [28, 29, 31, 38, 39, 40], [30, 31, 33, 39, 41, 42],
   [32, 33, 35, 41, 43, 44], [34, 35, 37, 43, 45, 46],
   [39, 40, 42, 47, 48, 49], [41, 42, 44, 48, 50, 51],
   [43, 44, 46, 50, 52, 53]]

/-- The two ends of each edge. -/
def edgeEnds : List (Vertex × Vertex) := [
   (0, 1), (0, 3), (2, 3), (2, 5), (4, 5), (4, 6), (1, 7), (7, 8),
   (3, 9), (7, 10), (9, 10), (5, 11), (9, 12), (11, 12), (6, 13), (11, 14),
   (13, 14), (13, 15), (8, 16), (16, 17), (10, 18), (16, 19), (18, 19), (12, 20),
   (18, 21), (20, 21), (14, 22), (20, 23), (22, 23), (15, 24), (22, 25), (24, 25),
   (24, 26), (17, 27), (19, 28), (27, 29), (28, 29), (21, 30), (28, 31), (30, 31),
   (23, 32), (30, 33), (32, 33), (25, 34), (32, 35), (34, 35), (26, 36), (34, 37),
   (36, 37), (29, 38), (31, 39), (38, 40), (39, 40), (33, 41), (39, 42), (41, 42),
   (35, 43), (41, 44), (43, 44), (37, 45), (43, 46), (45, 46), (40, 47), (42, 48),
   (47, 49), (48, 49), (44, 50), (48, 51), (50, 51), (46, 52), (50, 53), (52, 53)]

def corner (h : Hex) (v : Vertex) : Bool := (hexCorners.getD h.val []).contains v.val

def ends (e : Edge) : Vertex × Vertex := edgeEnds.getD e.val (0, 0)

def touches (e : Edge) (v : Vertex) : Bool := (ends e).1 == v || (ends e).2 == v

/-- The far end of an edge. -/
def other (e : Edge) (v : Vertex) : Vertex :=
  if (ends e).1 = v then (ends e).2 else (ends e).1

end Carranta
