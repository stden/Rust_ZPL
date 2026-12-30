import Std

/-! Executable specifications for the Rust ZPL converter. -/
namespace Zpl

/-- Each entry says whether a parsed label has a nonempty element list.
An invalid index is an error. Empty selections fall back to the first printable
label, or stay selected if the entire job is blank. -/
def selectLabel (labels : List Bool) (index : Nat) : Option Nat :=
  match labels[index]? with
  | none => none
  | some true => some index
  | some false => some ((labels.findIdx? id).getD index)

theorem selection_error (labels : List Bool) (i : Nat) :
    selectLabel labels i = none ↔ labels.length ≤ i := by
  unfold selectLabel
  cases h : labels[i]? with
  | none => simp [List.getElem?_eq_none_iff.mp h]
  | some b =>
    have : i < labels.length := List.getElem?_eq_some_iff.mp h |>.choose
    cases b <;> simp [Nat.not_le.mpr this]

theorem keep_printable {labels : List Bool} {i : Nat} (h : labels[i]? = some true) :
    selectLabel labels i = some i := by
  simp [selectLabel, h]

theorem fallback_first {labels : List Bool} {i : Nat} (h : labels[i]? = some false)
    (existsPrint : true ∈ labels) :
    ∃ j, selectLabel labels i = some j ∧ labels[j]? = some true ∧
      ∀ k, k < j → labels[k]? = some false := by
  have found : ∃ b ∈ labels, id b = true := ⟨true, existsPrint, rfl⟩
  have lt := List.findIdx_lt_length_of_exists found
  refine ⟨labels.findIdx id, ?_, ?_, ?_⟩
  · simp [selectLabel, h, List.findIdx?_eq_some_of_exists found]
  · rw [List.getElem?_eq_getElem lt]
    exact congrArg some (List.findIdx_getElem (w := lt))
  · intro k hk
    rw [List.getElem?_eq_getElem (Nat.lt_trans hk lt)]
    exact congrArg some (List.not_of_lt_findIdx hk)

theorem keep_blank {labels : List Bool} {i : Nat}
    (h : labels[i]? = some false) (blank : true ∉ labels) :
    selectLabel labels i = some i := by
  have noMatch : labels.findIdx? id = none := by
    simp [List.findIdx?_eq_none_iff, blank]
  simp [selectLabel, h, noMatch]

/- The legacy ZplDocument API emits all operands explicitly. Model its canonical
graphic fields, with natural numbers for the nonnegative numeric operands. -/
inductive Ink where
  | black | white
  deriving DecidableEq, Repr

inductive Slope where
  | left | right
  deriving DecidableEq, Repr

inductive Shape where
  | box (width height thickness : Nat) (ink : Ink) (rounding : Nat)
  | circle (diameter thickness : Nat) (ink : Ink)
  | diagonal (width height thickness : Nat) (ink : Ink) (slope : Slope)
  deriving DecidableEq, Repr

def Ink.code : Ink → String
  | .black => "B"
  | .white => "W"

def Slope.code : Slope → String
  | .left => "L"
  | .right => "R"

def parseInk : String → Option Ink
  | "B" => some .black
  | "W" => some .white
  | _ => none

def parseSlope : String → Option Slope
  | "L" => some .left
  | "R" => some .right
  | _ => none

def join (sep : Char) (fields : List String) : String :=
  String.intercalate (String.singleton sep) fields

def fields (sep : Char) (s : String) : List String :=
  (s.split sep).toList.map (·.copy)

/-- A token excludes the leading caret, as in ZplDocument::parse. -/
def encode : Shape → String
  | .box w h t c r => "GB" ++ join ',' [w.repr, h.repr, t.repr, c.code, r.repr]
  | .circle d t c => "GC" ++ join ',' [d.repr, t.repr, c.code]
  | .diagonal w h t c s => "GD" ++ join ',' [w.repr, h.repr, t.repr, c.code, s.code]

def decode (token : String) : Option Shape := do
  let 'G' :: tag :: args := token.toList | none
  match tag, fields ',' (String.ofList args) with
  | 'B', [w, h, t, c, r] =>
    return .box (← w.toNat?) (← h.toNat?) (← t.toNat?) (← parseInk c) (← r.toNat?)
  | 'C', [d, t, c] => return .circle (← d.toNat?) (← t.toNat?) (← parseInk c)
  | 'D', [w, h, t, c, s] =>
    return .diagonal (← w.toNat?) (← h.toNat?) (← t.toNat?) (← parseInk c) (← parseSlope s)
  | _, _ => none

private theorem fields_join {sep : Char} {xs : List String} (hne : xs ≠ [])
    (safe : ∀ s ∈ xs, sep ∉ s.toList) : fields sep (join sep xs) = xs := by
  exact (String.toList_split_intercalate safe).trans (ite_eq_right hne)

private theorem nonDigit {sep : Char} (h : sep.isDigit = false) (n : Nat) :
    sep ∉ n.repr.toList := by
  rw [Nat.toList_repr]
  intro mem
  have digit := Nat.isDigit_of_mem_toDigits (by decide) (by decide) mem
  simp [h] at digit

theorem decode_encode (shape : Shape) : decode (encode shape) = some shape := by
  have safe := nonDigit (sep := ',') (by decide)
  cases shape with
  | box w h t c r | circle w t c =>
    cases c <;>
      simp (disch := simp [-Nat.toList_repr, safe])
        [encode, decode, Ink.code, parseInk, fields_join]
  | diagonal w h t c s =>
    cases c <;> cases s <;>
      simp (disch := simp [-Nat.toList_repr, safe])
        [encode, decode, Ink.code, Slope.code, parseInk, parseSlope, fields_join]

/-- The modeled document has a single label with a separator after each shape. -/
def body : List Shape → List String
  | [] => ["XZ"]
  | shape :: rest => encode shape :: "FS" :: body rest

def generate (shapes : List Shape) : String :=
  join '^' ("" :: "XA" :: body shapes)

def parseBody : List String → Option (List Shape)
  | ["XZ"] => some []
  | token :: "FS" :: rest => do return (← decode token) :: (← parseBody rest)
  | _ => none

def parse (input : String) : Option (List Shape) :=
  match fields '^' input with
  | "" :: "XA" :: rest => parseBody rest
  | _ => none

private theorem encode_no_caret (shape : Shape) : '^' ∉ (encode shape).toList := by
  have safe := nonDigit (sep := '^') (by decide)
  cases shape with
  | box w h t c r | circle w t c =>
    cases c <;> simp [encode, Ink.code, join, -Nat.toList_repr, safe]
  | diagonal w h t c s =>
    cases c <;> cases s <;>
      simp [encode, Ink.code, Slope.code, join, -Nat.toList_repr, safe]

private theorem body_no_caret (shapes : List Shape) :
    ∀ token ∈ body shapes, '^' ∉ token.toList := by
  induction shapes with
  | nil => simp [body]
  | cons shape rest ih => simpa [body, encode_no_caret] using ih

private theorem parseBody_body (shapes : List Shape) :
    parseBody (body shapes) = some shapes := by
  induction shapes with
  | nil => rfl
  | cons shape rest ih => simp [body, parseBody, decode_encode, ih]

/-- Every shape survives serialization exactly once and in the original order. -/
theorem round_trip (shapes : List Shape) : parse (generate shapes) = some shapes := by
  unfold parse generate
  rw [fields_join (by simp) (by simpa using body_no_caret shapes)]
  exact parseBody_body shapes

-- Rust's test_graphic_shapes_round_trip reads this same fixture.
def sample : List Shape := [
  .box 60 40 2 .white 4,
  .circle 25 3 .black,
  .diagonal 50 20 1 .white .left
]

private def fixture := (include_str "graphics.zpl").trimAscii.copy

#guard generate sample == fixture
#guard parse fixture == some sample
#guard parse "^XA^GC25,3,B^FS" == none

end Zpl
