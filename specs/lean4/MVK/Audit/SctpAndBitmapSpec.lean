/-!
Machine-checked audit & bitmap bounds module for RunuX `ROADMAP.md` Track T2 / Milestone M2.

1. Disproves the false-as-stated universal closure of `sctp_state_machine_deterministic`
   from `MVK/Phase3/ConntrackSCTP.lean` (line 487), where the original `sorry` theorem
   asserts `∃ next_state : UInt8, True ∧ ∀ other : UInt8, True → other = next_state`
   (which falsely implies `UInt8` has cardinality 1).
2. Proves the corrected functional determinism theorem for any state transition table.
3. Proves safe bit-index word-bound invariants matching `crates/bitmap/src/lib.rs::KernelBitmap`.

Zero `sorry`, zero custom axioms.
-/

namespace MVK.Audit.SctpAndBitmapSpec

/-- Formal disproof of the false-as-stated `sctp_state_machine_deterministic` obligation
    (`MVK/Phase3/ConntrackSCTP.lean:487`), showing no proof can exist without correcting the spec. -/
theorem sctp_state_machine_deterministic_statement_is_false :
    ¬ (∃ (next_state : UInt8), True ∧ ∀ (other : UInt8), True → other = next_state) := by
  rintro ⟨ns, _, hall⟩
  have h0 : (0 : UInt8) = ns := hall 0 trivial
  have h1 : (1 : UInt8) = ns := hall 1 trivial
  have h01 : (0 : UInt8) = (1 : UInt8) := h0.trans h1.symm
  exact absurd h01 (by decide)

/-- Corrected functional determinism for any SCTP transition table `step`. -/
theorem sctp_transition_table_deterministic
    (step : Nat → UInt8 → UInt8 → UInt8)
    (dir : Nat) (chunk_type state : UInt8) :
    ∃ next_state : UInt8,
      next_state = step dir chunk_type state ∧
      ∀ other : UInt8, other = step dir chunk_type state → other = next_state := by
  exact ⟨step dir chunk_type state, rfl, fun _ h => h⟩

/-- `KernelBitmap::words_for_bits` ceiling formula: `nbits ≤ ((nbits + 63) / 64) * 64`. -/
theorem kernel_bitmap_words_cover_nbits (nbits : Nat) :
    nbits ≤ ((nbits + 63) / 64) * 64 := by
  omega

/-- Any valid bit index `idx < nbits` maps into a valid 64-bit word slot `idx / 64 < words`
    and a valid bit offset `idx % 64 < 64` whenever `(nbits + 63) / 64 ≤ words`. -/
theorem kernel_bitmap_index_in_bounds (nbits words idx : Nat)
    (hcap : (nbits + 63) / 64 ≤ words) (hidx : idx < nbits) :
    idx / 64 < words ∧ idx % 64 < 64 := by
  constructor <;> omega

/-- Reconstructing `idx` from `(word, bit) = (idx / 64, idx % 64)` is exact and injective. -/
theorem kernel_bitmap_word_bit_bijective (idx : Nat) :
    (idx / 64) * 64 + idx % 64 = idx := by
  omega

#print axioms sctp_state_machine_deterministic_statement_is_false
#print axioms sctp_transition_table_deterministic
#print axioms kernel_bitmap_words_cover_nbits
#print axioms kernel_bitmap_index_in_bounds
#print axioms kernel_bitmap_word_bit_bijective

end MVK.Audit.SctpAndBitmapSpec
