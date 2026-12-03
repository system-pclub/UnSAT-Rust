# Safe4U bug analysis

## TP files and comparison spreadsheet

- **Safe4U TP file.** It maps Safe4U’s `unsound` function alerts to reference rows by crate, function, and flagged unsafe API. The **86 reference rows** represent **65 distinct Safe4U alerts**, because one alert can match multiple rows. The comparison spreadsheet also reports **65 TP alerts and 40 FP alerts**. Four per-crate TP counts differ. The pairs below give the spreadsheet count first and the TP file’s distinct-alert count second. [Safe4U TP file](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/safe4u-tp.md#counting-check) · [Comparison spreadsheet](https://docs.google.com/spreadsheets/d/1R66-C7AFCoK7d3IbhbMm297010pAjeG7TAM-0EKW4iQ/edit?gid=1239422964#gid=1239422964)

  | Crate | Spreadsheet TP alerts | Safe4U TP file alerts |
  |---|---:|---:|
  | `arrow2` | 5 | 1 |
  | `fast-float` | 1 | 6 |
  | `i_triangle` | 6 | 4 |
  | `stackvector` | 0 | 1 |

- **RuKLEE TP file.** It matches **188** of the **215** reported reference rows to archived findings by crate, function, and unsafe API. Its additional table documents the other **27** rows and the available evidence for each. The gap spans eight crates. [RuKLEE TP file](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) · [Evidence for the additional 27 rows](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches) · [Comparison spreadsheet](https://docs.google.com/spreadsheets/d/1R66-C7AFCoK7d3IbhbMm297010pAjeG7TAM-0EKW4iQ/edit?gid=1239422964#gid=1239422964)

  | Crate | Spreadsheet TP rows | Local RuKLEE matches | Additional rows |
  |---|---:|---:|---:|
  | `azul-css` | 5 | 3 | 2 |
  | `cyberex` | 7 | 4 | 3 |
  | `i_triangle` | 5 | 4 | 1 |
  | `jomini` | 7 | 4 | 3 |
  | `revm-interpreter` | 21 | 8 | 13 |
  | `roqoqo-quest` | 3 | 2 | 1 |
  | `splay_tree` | 4 | 1 | 3 |
  | `talc` | 13 | 12 | 1 |

The counts and overlaps draw on the two TP files, the archived Safe4U and RuKLEE results, and the comparison spreadsheet. Some entries also cite archived reruns that reproduced a violation. Each entry records the available rerun status and any distinct obligation checked at the matching operation. The entries distinguish source review from executed reproductions and archived RuKLEE reruns. [Safe4U results](https://github.com/BurtonQin/UnSAT-Rust/tree/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini) · [RuKLEE results](https://github.com/BurtonQin/UnSAT-Rust/tree/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full) · [RuKLEE reference-row evidence](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) · [Comparison spreadsheet](https://docs.google.com/spreadsheets/d/1R66-C7AFCoK7d3IbhbMm297010pAjeG7TAM-0EKW4iQ/edit?gid=1239422964#gid=1239422964)

## Review scope

The archived Safe4U GPT-5 mini run contains 105 unsound function alerts across 30 crates. The TP and FP regions below record Shihao’s alert-level verdicts. The individual analyses give Boqin’s reviewed memory-safety verdicts. An alert based solely on an overly strict safety comment counts as FP. Under the function-level counting rule, a public function or public trait method can count as TP inside a private module, including when the item has no public re-export. The relevant entries record that visibility.

Each entry preserves the Safe4U ID and the matching RuKLEE reference rows or archived evidence. A passing rerun at the same operation can concern a different obligation. Source locations refer to the Safe4U snapshot. Each code block gives the source path and original line numbers. The `// <-` comments mark the calls associated with a Safe4U `No` judgment and describe the check. One `unsound` function alert can contain several checks for one API. The inline note summarizes those checks and the raw result retains their full text. `// ...` marks omitted source. An independent source observation can disagree with the benchmark label, so the analysis records the evidence and states the reviewed verdict.

## Per-crate totals

Shihao’s columns use the original spreadsheet totals, which differ from the region counts for the four crates listed above. Boqin’s columns use the reviewed verdicts. The TP in RuKLEE column counts each distinct Boqin TP alert once when it matches a RuKLEE reference row by crate, function, and unsafe API. The 65 matching alerts cover 86 reference rows. None of Boqin’s reviewed FPs has an exact match. [Comparison spreadsheet](https://docs.google.com/spreadsheets/d/1R66-C7AFCoK7d3IbhbMm297010pAjeG7TAM-0EKW4iQ/edit?gid=1239422964#gid=1239422964) · [Safe4U reference matches](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/safe4u-tp.md) · [RuKLEE reference matches](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md)

| Crate | Shihao TP | Shihao FP | Boqin TP | Boqin FP | TP in RuKLEE |
|---|---:|---:|---:|---:|---:|
| `aegis-0.9.12` | 0 | 0 | 0 | 0 | 0 |
| `arrow2-0.18.0` | 5 | 15 | 10 | 10 | 1 |
| `azul-css-0.0.8` | 1 | 1 | 1 | 1 | 1 |
| `bitm-0.4.2` | 2 | 0 | 2 | 0 | 2 |
| `cyberex-0.3.12` | 3 | 0 | 3 | 0 | 3 |
| `falcon_capstone-0.5.2` | 1 | 1 | 1 | 1 | 1 |
| `fast-able-1.11.17` | 1 | 0 | 1 | 0 | 1 |
| `fast-float-0.2.0` | 1 | 5 | 6 | 0 | 6 |
| `file_mmap-0.20.0` | 1 | 0 | 1 | 0 | 1 |
| `grubbnet-0.1.7` | 1 | 0 | 1 | 0 | 1 |
| `halo2curves-axiom-0.7.0` | 0 | 0 | 0 | 0 | 0 |
| `hftbacktest-0.4.0` | 2 | 3 | 3 | 2 | 2 |
| `hugepage-rs-0.1.0` | 0 | 0 | 0 | 0 | 0 |
| `i_tree-0.9.0` | 2 | 0 | 2 | 0 | 2 |
| `i_triangle-0.26.0` | 6 | 1 | 5 | 2 | 4 |
| `jh-0.1.0` | 1 | 0 | 1 | 0 | 1 |
| `jomini-0.27.0` | 3 | 3 | 3 | 3 | 3 |
| `lurk-cli-0.3.8` | 1 | 0 | 1 | 0 | 1 |
| `memmap-0.7.0` | 2 | 0 | 2 | 0 | 2 |
| `meshopt-0.3.0` | 6 | 0 | 6 | 0 | 6 |
| `parsepatch-0.3.1` | 1 | 0 | 1 | 0 | 1 |
| `ptr_hash-0.1.1` | 2 | 0 | 2 | 0 | 2 |
| `qwt-0.2.0` | 0 | 0 | 0 | 0 | 0 |
| `revm-interpreter-10.0.3` | 7 | 5 | 7 | 5 | 7 |
| `roqoqo-quest-0.14.4` | 1 | 0 | 1 | 0 | 1 |
| `rust-crypto-0.2.36` | 7 | 2 | 7 | 2 | 7 |
| `shaman-0.1.0` | 6 | 2 | 6 | 2 | 6 |
| `splay_tree-0.3.1` | 2 | 0 | 2 | 0 | 2 |
| `stackvector-1.1.1` | 0 | 1 | 1 | 0 | 1 |
| `talc-5.0.3` | 0 | 1 | 0 | 1 | 0 |
| **Total** | **65** | **40** | **76** | **29** | **65** |

## Disagreements for further verdict

| Safe4U ID | Shihao | Boqin | Reason for Boqin’s verdict |
|---|---|---|---|
| `arrow2-0.18.0/src/offset.rs/start_end/156` | FP | TP | Constructor overflow can invalidate the offsets invariant used by the bounds check. [FP 1](#fp-1--start_end) |
| `arrow2-0.18.0/src/array/growable/utils.rs/build_extend_null_bits/6` | FP | TP | The bitmap copy can exceed the source range when debug assertions are disabled. [FP 7](#fp-7--build_extend_null_bits) |
| `arrow2-0.18.0/src/array/map/mod.rs/slice/114` | FP | TP | Integer overflow can bypass the map slice bounds check. [FP 8](#fp-8--slice) |
| `arrow2-0.18.0/src/array/list/mod.rs/slice/113` | FP | TP | Integer overflow can bypass the list slice bounds check. [FP 10](#fp-10--slice) |
| `arrow2-0.18.0/src/array/dictionary/mod.rs/key_value/368` | FP | TP | An all-null dictionary can retain a key that violates the unchecked conversion contract. [FP 12](#fp-12--key_value) |
| `arrow2-0.18.0/src/array/dictionary/mod.rs/value/386` | FP | TP | An all-null dictionary can retain a key that violates the unchecked conversion contract. [FP 13](#fp-13--value) |
| `arrow2-0.18.0/src/array/dictionary/value_map.rs/try_push_valid/133` | FP | TP | A failed push can leave a dictionary entry pointing past the values buffer. [FP 14](#fp-14--try_push_valid) |
| `arrow2-0.18.0/src/bitmap/immutable.rs/sliced/199` | FP | TP | Integer overflow can bypass the bitmap slice bounds check. [FP 15](#fp-15--sliced) |
| `arrow2-0.18.0/src/buffer/immutable.rs/get_mut_slice/230` | FP | TP | A wrapped slice range can reach an unchecked mutable access. [FP 16](#fp-16--get_mut_slice) |
| `hftbacktest-0.4.0/src/backtest/data/npy/mod.rs/read_npy/167` | FP | TP | The payload alignment check can accept an address that is misaligned for the element type. [FP 24](#fp-24--read_npy) |
| `i_triangle-0.26.0/src/delaunay/delaunay.rs/to_triangulation/13` | FP | TP | Integer overflow in the point-buffer size can invalidate the pointer offset. [FP 26](#fp-26--to_triangulation) |

## Safe4U true positives with no exact RuKLEE reference match

Of Boqin’s 76 true positives, 11 have no exact match by crate, function, and unsafe API in RuKLEE’s 215 reference rows. Individual analyses record related archive findings where available. [RuKLEE reference list](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) · [Safe4U reference matches](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/safe4u-tp.md)

| Safe4U ID | Boqin verdict | Source file | Analysis |
|---|---|---|---|
| `arrow2-0.18.0/src/offset.rs/start_end/156` | TP | [Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/offset.rs#L157) | [FP 1](#fp-1--start_end) |
| `arrow2-0.18.0/src/array/growable/utils.rs/build_extend_null_bits/6` | TP | [Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/growable/utils.rs#L5) | [FP 7](#fp-7--build_extend_null_bits) |
| `arrow2-0.18.0/src/array/map/mod.rs/slice/114` | TP | [Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/map/mod.rs#L115) | [FP 8](#fp-8--slice) |
| `arrow2-0.18.0/src/array/list/mod.rs/slice/113` | TP | [Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/list/mod.rs#L114) | [FP 10](#fp-10--slice) |
| `arrow2-0.18.0/src/array/dictionary/mod.rs/key_value/368` | TP | [Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/dictionary/mod.rs#L369) | [FP 12](#fp-12--key_value) |
| `arrow2-0.18.0/src/array/dictionary/mod.rs/value/386` | TP | [Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/dictionary/mod.rs#L387) | [FP 13](#fp-13--value) |
| `arrow2-0.18.0/src/array/dictionary/value_map.rs/try_push_valid/133` | TP | [Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/dictionary/value_map.rs#L134) | [FP 14](#fp-14--try_push_valid) |
| `arrow2-0.18.0/src/bitmap/immutable.rs/sliced/199` | TP | [Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/bitmap/immutable.rs#L200) | [FP 15](#fp-15--sliced) |
| `arrow2-0.18.0/src/buffer/immutable.rs/get_mut_slice/230` | TP | [Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/buffer/immutable.rs#L231) | [FP 16](#fp-16--get_mut_slice) |
| `hftbacktest-0.4.0/src/backtest/data/npy/mod.rs/read_npy/167` | TP | [Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/hftbacktest-0.4.0/src/backtest/data/npy/mod.rs#L168) | [FP 24](#fp-24--read_npy) |
| `i_triangle-0.26.0/src/delaunay/delaunay.rs/to_triangulation/13` | TP | [Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/i_triangle-0.26.0/src/delaunay/delaunay.rs#L14) | [FP 26](#fp-26--to_triangulation) |

## TP region (Shihao)

### arrow2-0.18.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/arrow2-0.18.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/arrow2-0.18.0/run.log) · [Rerun log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/arrow2-0.18.0/rerun.log)

#### TP 1 — `last`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/offset.rs/last/145`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 22.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/offset.rs#L146) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/arrow2-0.18.0/full-matrix-results.json)

```text
// src/offset.rs
  13 | pub struct Offsets<O: Offset>(Vec<O>);

  59 | impl<O: Offset> Offsets<O> {
     | // ...
  68 | pub fn new_zeroed(length: usize) -> Self {
  69 |     Self(vec![O::zero(); length + 1])
  70 | }
     | // ...
 304 | }

  59 | impl<O: Offset> Offsets<O> {
     | // ...
 146 | pub fn last(&self) -> &O {
 147 |     match self.0.last() {
 148 |         Some(element) => element,
 149 |         None => unsafe { unreachable_unchecked() }, // <- Safe4U (unreachable_unchecked): Reaching this function results in Undefined Behavior.
 150 |     }
 151 | }
     | // ...
 304 | }
```

**Analysis.** The safe constructor uses length + 1 for the sentinel. With overflow checks disabled, that sum can wrap and leave the table empty. The last accessor then reaches its unreachable branch. The archived full matrix records low-confidence SAT at this operation.

### azul-css-0.0.8

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/azul-css-0.0.8/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/azul-css-0.0.8/run.log)

#### TP 2 — `copy_from_bytes`

- **Crate** `azul-css-0.0.8`
- **Safe4U ID** `azul-css-0.0.8/src/corety.rs/copy_from_bytes/508`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 23, 24. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/azul-css-0.0.8/src/corety.rs#L509) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/azul-css-0.0.8/full-matrix-results.json)

```text
// src/corety.rs
 491 | impl_vec!(u8, U8Vec, U8VecDestructor, U8VecDestructorType, U8VecSlice, OptionU8);

 501 | impl U8Vec {
     | // ...
 509 | pub fn copy_from_bytes(ptr: *const u8, start: usize, len: usize) -> Self {
 510 |     if ptr.is_null() || len == 0 {
 511 |         return Self::new();
 512 |     }
 513 |     debug_assert!(
 514 |         start.checked_add(len).is_some(),
 515 |         "U8Vec::copy_from_bytes: start + len overflows"
 516 |     );
 517 |     let slice = unsafe { core::slice::from_raw_parts(ptr.add(start), len) }; // <- Safe4U (from_raw_parts): `data` must be valid for reads of `len * mem::size_of::<T>()` bytes. (+4 more No checks for this API in the raw result.) | Safe4U (add): The byte offset `count * size_of::<T>()`, computed without wrapping around, must fit in an `isize`. (+3 more No checks for this API in the raw result.)
 518 |     Self::from_vec(slice.to_vec())
 519 | }
     | // ...
 520 | }

// src/macros.rs
  74 | #[repr(C)]
  75 | pub struct $struct_name {
  76 |     ptr: *const $struct_type,
  77 |     len: usize,
  78 |     cap: usize,
  79 |     destructor: $destructor_name,
  80 | }
```

**Analysis.** The public safe function accepts a raw pointer. Null and length checks do not establish the allocation bounds required by add and from_raw_parts.

### bitm-0.4.2

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/bitm-0.4.2/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/bitm-0.4.2/run.log)

#### TP 3 — `try_rank`

- **Crate** `bitm-0.4.2`
- **Safe4U ID** `bitm-0.4.2/src/rank_select/mod.rs/try_rank/322`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 28. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/bitm-0.4.2/src/rank_select/mod.rs#L323) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/bitm-0.4.2/full-matrix-results.json)

```text
// src/rank_select/mod.rs
 294 | pub struct RankSimple<BV = Box<[u64]>> {
 295 |     pub content: BV,
 296 |     pub ranks: Box<[u32]>,
 297 | }

 310 | impl<BV: Deref<Target = [u64]>> RankSimple<BV> {
     | // ...
 323 | pub fn try_rank(&self, index: usize) -> Option<u32> {
 324 |     let word_idx = index / 64;
 325 |     let word_offset = index as u8 % 64;
 326 |     let block = index / 512;
 327 |     let mut r = (self.content.get(word_idx)? & n_lowest_bits(word_offset)).count_ones() as u32;
 328 |     r += unsafe{self.ranks.get_unchecked(block)}; // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
 329 |     for w in block * (512 / 64)..word_idx {
 330 |         r += unsafe{self.content.get_unchecked(w)}.count_ones(); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
 331 |     }
 332 |     Some(r)
 333 | }
     | // ...
 347 | }
```

**Analysis.** The checked content lookup does not bound the index into the separately mutable public ranks table.

#### TP 4 — `select64`

- **Crate** `bitm-0.4.2`
- **Safe4U ID** `bitm-0.4.2/src/rank_select/select.rs/select64/93`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 29. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/bitm-0.4.2/src/rank_select/select.rs#L94) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/bitm-0.4.2/full-matrix-results.json)

```text
// src/rank_select/select.rs
  94 | #[inline] pub fn select64(n: u64, rank: u8) -> u8 {
     | // ...
  97 |     #[cfg(not(all(any(target_arch = "x86", target_arch = "x86_64"), target_feature = "bmi2")))] {
  98 |         use std::num::Wrapping as W;
 100 |         let rank = W(rank as u64);
 101 |         const ONES_STEP4: W<u64> = W(0x1111111111111111);
 102 |         const ONES_STEP8: W<u64> = W(0x0101010101010101);
 103 |         const MSB_STEP8: W<u64> = W(0x80 * ONES_STEP8.0);
 105 |         let mut s = W(n);
 106 |         s = s - ((s & W(0xA) * ONES_STEP4) >> 1);
 107 |         s = (s & W(0x3) * ONES_STEP4) + ((s >> 2) & W(0x3) * ONES_STEP4);
 108 |         s = (s + (s >> 4)) & W(0xF) * ONES_STEP8;
 109 |         let byte_sums = s * ONES_STEP8;
 111 |         let step8 = rank * ONES_STEP8;
 112 |         let geq_step8 = ((step8 | MSB_STEP8) - byte_sums) & MSB_STEP8;
 113 |         let place = geq_step8.0.count_ones() as u8 * 8;
 114 |         let byte_rank = rank.0 - (((byte_sums.0 << 8) >> place) & 0xFF);
 115 |         place + unsafe { SELECT_U8.get_unchecked((((n >> place) & 0xFF) | (byte_rank << 8)) as usize) } // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
     | // ...
 124 |     }
 125 | }
```

**Analysis.** The non-BMI2 path derives an index outside the 2,048-entry SELECT_U8 table. The archived testcase uses fixed arguments. The symbolic rerun reports SAT for the out-of-bounds check at the same lookup. [`step2-supplement-1` at `src/rank_select/select.rs:115:26`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/bitm-0.4.2/src-rank_select-select-rs-115-26/step2-supplement-1/result.json)

### cyberex-0.3.12

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/cyberex-0.3.12/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/cyberex-0.3.12/run.log)

#### TP 5 — `delete`

- **Crate** `cyberex-0.3.12`
- **Safe4U ID** `cyberex-0.3.12/src/void.rs/delete/91`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 34. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/cyberex-0.3.12/src/void.rs#L92) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/cyberex-0.3.12/full-matrix-results.json)

```text
// src/void.rs
  92 | pub fn delete<T>(ctx: *mut c_void) {
  93 |     drop(unsafe { Box::from_raw(ctx as *mut _ as *mut T) }); // <- Safe4U (from_raw): `raw` must point to memory allocated in accordance with `Box`’s memory layout.
  94 | }
```

**Analysis.** The public safe function accepts a raw pointer and reconstructs a Box without establishing ownership or allocation layout.

#### TP 6 — `cchar_to_string`

- **Crate** `cyberex-0.3.12`
- **Safe4U ID** `cyberex-0.3.12/src/xffi/sto.rs/cchar_to_string/12`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 36.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/cyberex-0.3.12/src/xffi/sto.rs#L13) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/cyberex-0.3.12/full-matrix-results.json)

```text
// src/xffi/sto.rs
  13 | pub fn cchar_to_string(c_str: *const c_char) -> String {
  14 |     if c_str.is_null() {
  15 |         return String::new();
  16 |     }
  17 |     unsafe { CStr::from_ptr(c_str).to_string_lossy().into_owned() } // <- Safe4U (from_ptr): readable range, NUL termination, single allocation, isize::MAX bound (4 No checks).
  18 | }
```

**Analysis.** The public safe interface cannot establish that a non-null raw pointer points to readable, NUL-terminated storage.

#### TP 7 — `string_to_buffer`

- **Crate** `cyberex-0.3.12`
- **Safe4U ID** `cyberex-0.3.12/src/xffi/xtr.rs/string_to_buffer/2`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 37. Safe4U-only rows for this alert: 38. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **Included in RuKLEE’s additional 27 TP reports**, reference row 38. Row 38 archive context — Archived full matrix records `reached-timeout` at `src/xffi/xtr.rs:11`. [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/cyberex-0.3.12/src/xffi/xtr.rs#L3) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/cyberex-0.3.12/full-matrix-results.json)

```text
// src/xffi/xtr.rs
   3 | pub fn string_to_buffer(s: &str, buf: *mut u8, buf_max: usize) {
   4 |     if buf.is_null() || buf_max == 0 {
   5 |         return;
   6 |     }
   7 |     let len = std::cmp::min(buf_max - 1, s.len());
   9 |     unsafe {
  10 |         copy_nonoverlapping(s.as_ptr(), buf as *mut _, len); // <- Safe4U (copy_nonoverlapping): `dst` must be valid for writes of `count * size_of::<T>()` bytes. (+1 more No checks for this API in the raw result.)
  11 |         buf.add(len).write_bytes(0_u8, 1); // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+2 more No checks for this API in the raw result.)
  12 |     }
  13 | }
```

**Analysis.** The safe interface accepts a raw destination and a caller-supplied limit without establishing the destination allocation.

### falcon_capstone-0.5.2

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/falcon_capstone-0.5.2/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/falcon_capstone-0.5.2/run.log)

#### TP 8 — `get`

- **Crate** `falcon_capstone-0.5.2`
- **Safe4U ID** `falcon_capstone-0.5.2/src/capstone.rs/get/385`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 41. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/falcon_capstone-0.5.2/src/capstone.rs#L366) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/falcon_capstone-0.5.2/full-matrix-results.json)

```text
// src/capstone.rs
 351 | pub struct InstrBuf {
 352 |     ptr: *mut cs_insn,
 353 |     count: usize,
 354 |     decode_detail: bool,
 355 |     arch: cs_arch,
 356 | }

 366 | impl InstrBuf {
 371 | pub fn new(insn: *mut cs_insn, count: usize, decode_detail: bool, arch: cs_arch) -> InstrBuf {
 372 |     InstrBuf {
 373 |         ptr: insn,
 374 |         count,
 375 |         decode_detail,
 376 |         arch,
 377 |     }
 378 | }
     | // ...
 386 | pub fn get(&self, index: usize) -> Option<Instr> {
 387 |     if index >= self.count {
 388 |         return None;
 389 |     }
 391 |     let insn;
     | // ...
 394 |     unsafe { insn = &(*(self.ptr.add(index))) } // <- Safe4U (add): If the computed offset is non-zero, the pointer range must not wrap around the edge of the address space.
 395 |     Some(Instr::new(insn, self.decode_detail, self.arch))
 396 | }
     | // ...
 402 | }
```

**Analysis.** The safe public constructor `InstrBuf::new` stores the supplied `insn` pointer and `count` without checking whether the allocation holds `count` instructions. The guard in `get` establishes `index < self.count`, so `self.ptr.add(index)` can still leave the allocation if the recorded count exceeds the number of instructions it holds. RuKLEE reproduced the allocation-range violation in a symbolic rerun. [`step2-core-rule-617` at `src/capstone.rs:394:28`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/falcon_capstone-0.5.2/src-capstone-rs-394-28/step2-core-rule-617/result.json)

### fast-able-1.11.17

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/fast-able-1.11.17/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/fast-able-1.11.17/run.log)

#### TP 9 — `get_uncheck`

- **Crate** `fast-able-1.11.17`
- **Safe4U ID** `fast-able-1.11.17/src/vec.rs/get_uncheck/182`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 42. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/fast-able-1.11.17/src/vec.rs#L183) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/fast-able-1.11.17/full-matrix-results.json)

```text
// src/vec.rs
  10 | pub struct SyncVec<V> {
  11 |     dirty: UnsafeCell<Vec<V>>,
  13 |     #[cfg(feature = "reentrant_lock")]
  14 |     lock: parking_lot::ReentrantMutex<()>,
  16 |     #[cfg(feature = "std_lock")]
  17 |     lock: std::sync::Mutex<()>,
  18 | }

  51 | impl<V> SyncVec<V> {
     | // ...
 183 | pub fn get_uncheck(&self, index: usize) -> &V {
 184 |     unsafe { (&*self.dirty.get()).get_unchecked(index) } // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
 185 | }
     | // ...
 245 | }
```

**Analysis.** The public safe method forwards the caller index directly to get_unchecked.

### fast-float-0.2.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/fast-float-0.2.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/fast-float-0.2.0/run.log)

#### TP 10 — `step_by`

- **Crate** `fast-float-0.2.0`
- **Safe4U ID** `fast-float-0.2.0/src/common.rs/step_by/21`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 45. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/fast-float-0.2.0/src/common.rs#L22) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/fast-float-0.2.0/full-matrix-results.json)

```text
// src/common.rs
   5 | pub struct AsciiStr<'a> {
   6 |     ptr: *const u8,
   7 |     end: *const u8,
   8 |     _marker: PhantomData<&'a [u8]>,
   9 | }

  11 | impl<'a> AsciiStr<'a> {
     | // ...
  22 | pub fn step_by(&mut self, n: usize) -> &mut Self {
  23 |     unsafe { self.ptr = self.ptr.add(n) }; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+3 more No checks for this API in the raw result.)
  24 |     self
  25 | }
     | // ...
 104 | }
```

**Analysis.** **Reviewed verdict — TP under the requested function-level counting rule.** AsciiStr::step_by is pub inside the private common module and is not re-exported. In a direct internal call, AsciiStr::new(&[0u8]).step_by(2) performs ptr.add(2) beyond the one-byte allocation, violating pointer arithmetic requirements even before a dereference. Record the visibility restriction separately. The normal public parser callers reviewed here bound their steps. The archived passing symbolic rerun supplies helper-level evidence.

**Supporting source.** [src/number.rs line 62](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/fast-float-0.2.0/src/number.rs#L62) · [src/lib.rs line 65](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/fast-float-0.2.0/src/lib.rs#L65)

#### TP 11 — `check_len`

- **Crate** `fast-float-0.2.0`
- **Safe4U ID** `fast-float-0.2.0/src/common.rs/check_len/76`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 43. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/fast-float-0.2.0/src/common.rs#L77) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/fast-float-0.2.0/full-matrix-results.json)

```text
// src/common.rs
   5 | pub struct AsciiStr<'a> {
   6 |     ptr: *const u8,
   7 |     end: *const u8,
   8 |     _marker: PhantomData<&'a [u8]>,
   9 | }

  11 | impl<'a> AsciiStr<'a> {
     | // ...
  77 | pub fn check_len(&self, n: usize) -> bool {
  78 |     unsafe { self.ptr.add(n) <= self.end } // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+3 more No checks for this API in the raw result.)
  79 | }
     | // ...
 104 | }
```

**Analysis.** The public parse path can reach the cursor check with a short suffix. Pointer add executes before its endpoint comparison.

#### TP 12 — `read_u64`

- **Crate** `fast-float-0.2.0`
- **Safe4U ID** `fast-float-0.2.0/src/common.rs/read_u64/90`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 44. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/fast-float-0.2.0/src/common.rs#L91) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/fast-float-0.2.0/full-matrix-results.json)

```text
// src/common.rs
   5 | pub struct AsciiStr<'a> {
   6 |     ptr: *const u8,
   7 |     end: *const u8,
   8 |     _marker: PhantomData<&'a [u8]>,
   9 | }

  11 | impl<'a> AsciiStr<'a> {
     | // ...
  82 | pub fn try_read_u64(&self) -> Option<u64> {
  83 |     if self.check_len(8) {
  84 |         Some(self.read_u64())
  85 |     } else {
  86 |         None
  87 |     }
  88 | }
     | // ...
 104 | }

  11 | impl<'a> AsciiStr<'a> {
     | // ...
  91 | pub fn read_u64(&self) -> u64 {
  92 |     debug_assert!(self.check_len(8));
  93 |     let mut value = 0_u64;
  94 |     let src = self.ptr;
  95 |     let dst = &mut value as *mut _ as *mut u8;
  96 |     unsafe { ptr::copy_nonoverlapping(src, dst, 8) }; // <- Safe4U (copy_nonoverlapping): `src` must be valid for reads of `count * size_of::<T>()` bytes. (+1 more No checks for this API in the raw result.)
  97 |     value
  98 | }
     | // ...
 104 | }
```

**Analysis.** In a default release build, `read_u64` performs the eight-byte copy without its local `debug_assert!`. RuKLEE's archived symbolic rerun reproduced the read-bounds violation in a direct call to `read_u64`. [RuKLEE result](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/fast-float-0.2.0/src-common-rs-96-18/step2-core-rule-488/result.json)

#### TP 13 — `get_at`

- **Crate** `fast-float-0.2.0`
- **Safe4U ID** `fast-float-0.2.0/src/common.rs/get_at/108`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 46. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/fast-float-0.2.0/src/common.rs#L109) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/fast-float-0.2.0/full-matrix-results.json)

```text
// src/common.rs
 107 | pub trait ByteSlice: AsRef<[u8]> + AsMut<[u8]> {
     | // ...
 109 | fn get_at(&self, i: usize) -> u8 {
 110 |     unsafe { *self.as_ref().get_unchecked(i) } // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
 111 | }
     | // ...
 176 | }
```

**Analysis.** **Reviewed verdict — TP under the requested function-level counting rule.** ByteSlice is a pub trait inside the private common module and is not re-exported. Its default get_at method is public through that trait. An internal call on an empty u8 slice with i=0 reaches get_unchecked(0), violating the slice bound. Record that downstream crates cannot name this trait through the crate API. The public parser callers reviewed here provide the missing range checks. The archived passing symbolic rerun supplies helper-level evidence.

**Supporting source.** [src/number.rs line 222](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/fast-float-0.2.0/src/number.rs#L222)

#### TP 14 — `read_u64`

- **Crate** `fast-float-0.2.0`
- **Safe4U ID** `fast-float-0.2.0/src/common.rs/read_u64/159`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 47. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/fast-float-0.2.0/src/common.rs#L160) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/fast-float-0.2.0/full-matrix-results.json)

```text
// src/common.rs
 107 | pub trait ByteSlice: AsRef<[u8]> + AsMut<[u8]> {
     | // ...
 160 | fn read_u64(&self) -> u64 {
 161 |     debug_assert!(self.as_ref().len() >= 8);
 162 |     let mut value = 0_u64;
 163 |     let src = self.as_ref().as_ptr();
 164 |     let dst = &mut value as *mut _ as *mut u8;
 165 |     unsafe { ptr::copy_nonoverlapping(src, dst, 8) }; // <- Safe4U (copy_nonoverlapping): `src` must be valid for reads of `count * size_of::<T>()` bytes.
 166 |     value
 167 | }
     | // ...
 176 | }

// src/decimal.rs
 190 | pub fn parse_decimal(mut s: &[u8]) -> Decimal {
     | // ...
 192 |     let mut d = Decimal::default();
 193 |     let start = s;
 194 |     let c = s.get_first();
 195 |     d.negative = c == b'-';
 196 |     if c == b'-' || c == b'+' {
     | // ...
 204 |         if d.num_digits == 0 {
 205 |             s = s.skip_chars(b'0');
 206 |         }
 207 |         if cfg!(target_endian = "little") {
 208 |             while s.len() >= 8 && d.num_digits + 8 < Decimal::MAX_DIGITS {
 209 |                 let v = s.read_u64();
 210 |                 if !is_8digits_le(v) {
 211 |                     break;
 212 |                 }
 213 |                 d.digits[d.num_digits..].write_u64(v - 0x3030_3030_3030_3030);
 214 |                 d.num_digits += 8;
 215 |                 s = s.advance(8);
 216 |             }
 217 |         }
 218 |         parse_digits(&mut s, |digit| d.try_add_digit(digit));
     | // ...
 259 |     d
 260 | }
```

**Analysis.** With debug assertions disabled, `ByteSlice::read_u64` copies eight bytes without checking the source length. RuKLEE's archived symbolic rerun reproduced the read-bounds violation in a direct call to this method. [RuKLEE result](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/fast-float-0.2.0/src-common-rs-165-18/step2-core-rule-488/result.json)

#### TP 15 — `write_u64`

- **Crate** `fast-float-0.2.0`
- **Safe4U ID** `fast-float-0.2.0/src/common.rs/write_u64/169`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 48. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/fast-float-0.2.0/src/common.rs#L170) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/fast-float-0.2.0/full-matrix-results.json)

```text
// src/common.rs
 107 | pub trait ByteSlice: AsRef<[u8]> + AsMut<[u8]> {
     | // ...
 170 | fn write_u64(&mut self, value: u64) {
 171 |     debug_assert!(self.as_ref().len() >= 8);
 172 |     let src = &value as *const _ as *const u8;
 173 |     let dst = self.as_mut().as_mut_ptr();
 174 |     unsafe { ptr::copy_nonoverlapping(src, dst, 8) }; // <- Safe4U (copy_nonoverlapping): `dst` must be valid for writes of `count * size_of::<T>()` bytes.
 175 | }
     | // ...
 176 | }

// src/decimal.rs
 190 | pub fn parse_decimal(mut s: &[u8]) -> Decimal {
     | // ...
 192 |     let mut d = Decimal::default();
 193 |     let start = s;
 194 |     let c = s.get_first();
 195 |     d.negative = c == b'-';
 196 |     if c == b'-' || c == b'+' {
     | // ...
 204 |         if d.num_digits == 0 {
 205 |             s = s.skip_chars(b'0');
 206 |         }
 207 |         if cfg!(target_endian = "little") {
 208 |             while s.len() >= 8 && d.num_digits + 8 < Decimal::MAX_DIGITS {
 209 |                 let v = s.read_u64();
 210 |                 if !is_8digits_le(v) {
 211 |                     break;
 212 |                 }
 213 |                 d.digits[d.num_digits..].write_u64(v - 0x3030_3030_3030_3030);
 214 |                 d.num_digits += 8;
 215 |                 s = s.advance(8);
 216 |             }
 217 |         }
 218 |         parse_digits(&mut s, |digit| d.try_add_digit(digit));
     | // ...
 259 |     d
 260 | }
```

**Analysis.** With debug assertions disabled, `ByteSlice::write_u64` copies eight bytes without checking the destination length. RuKLEE's archived symbolic rerun reproduced the write-bounds violation in a direct call to this method. [RuKLEE result](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/fast-float-0.2.0/src-common-rs-174-18/step2-core-rule-489/result.json)

### file_mmap-0.20.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/file_mmap-0.20.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/file_mmap-0.20.0/run.log)

#### TP 16 — `write`

- **Crate** `file_mmap-0.20.0`
- **Safe4U ID** `file_mmap-0.20.0/src/lib.rs/write/82`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 49, 50. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/file_mmap-0.20.0/src/lib.rs#L83) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/file_mmap-0.20.0/full-matrix-results.json)

```text
// src/lib.rs
  14 | pub struct FileMmap {
  15 |     file: fs::File,
  16 |     mmap: ManuallyDrop<MmapRaw>,
  17 | }

  33 | impl FileMmap {
     | // ...
  83 | pub fn write(&mut self, addr: isize, bytes: &[u8]) -> io::Result<()> {
  84 |     let mut memory =
  85 |         unsafe { std::slice::from_raw_parts_mut(self.as_mut_ptr().offset(addr), bytes.len()) }; // <- Safe4U (from_raw_parts_mut): `data` must be non-null and properly aligned, including for zero-length slices and slices of zero-sized types. (+5 more No checks for this API in the raw result.) | Safe4U (offset): If the computed offset is non-zero, the entire memory range between `self` and the result must remain within the bounds of that allocated object and must not wrap around the edge of the address space.
  86 |     memory.write_all(bytes)
  87 | }
     | // ...
  88 | }
```

**Analysis.** The safe write method uses the caller-supplied offset and length to construct a mutable slice without checking the mapping bounds.

### grubbnet-0.1.7

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/grubbnet-0.1.7/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/grubbnet-0.1.7/run.log)

#### TP 17 — `drain`

- **Crate** `grubbnet-0.1.7`
- **Safe4U ID** `grubbnet-0.1.7/src/buffer.rs/drain/20`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 51, 52. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/grubbnet-0.1.7/src/buffer.rs#L21) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/grubbnet-0.1.7/full-matrix-results.json)

```text
// src/buffer.rs
   7 | pub struct NetworkBuffer {
   8 |     pub data: [u8; MAX_BUFFER_SIZE],
   9 |     pub offset: usize,
  10 | }

  12 | impl NetworkBuffer {
     | // ...
  21 | pub fn drain(&mut self, count: usize) {
  22 |     unsafe {
  23 |         use std::ptr;
  24 |         ptr::copy( // <- Safe4U (copy): `src` must be valid for reads of `count * size_of::<T>()` bytes, and it must remain valid even when `dst` is written for `count * size_of::<T>()` bytes. If the memory ranges overlap, `src` and `dst` must not be subject to aliasing restrictions relative to each other. (+1 more No checks for this API in the raw result.)
  25 |             self.data.as_ptr().offset(count as isize), // <- Safe4U (offset): The computed byte offset `count * size_of::<T>()` must fit in `isize` without wrapping around. (+1 more No checks for this API in the raw result.)
  26 |             self.data.as_mut_ptr(),
  27 |             self.offset - count,
  28 |         );
  29 |     }
  31 |     self.offset -= count;
  32 | }
     | // ...
  38 | }
```

**Analysis.** The public drain method performs pointer arithmetic and a copy without bounding count against the buffer or its used length.

### hftbacktest-0.4.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/hftbacktest-0.4.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/hftbacktest-0.4.0/run.log)

#### TP 18 — `at`

- **Crate** `hftbacktest-0.4.0`
- **Safe4U ID** `hftbacktest-0.4.0/src/backtest/data/mod.rs/at/159`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 54. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/hftbacktest-0.4.0/src/backtest/data/mod.rs#L160) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/hftbacktest-0.4.0/full-matrix-results.json)

```text
// src/backtest/data/mod.rs
 125 | pub struct DataPtr {
 126 |     ptr: *mut [u8],
 127 |     managed: bool,
 128 | }

 130 | impl DataPtr {
     | // ...
 160 | pub fn at(&self, index: usize) -> *const u8 {
 161 |     let ptr = self.ptr as *const u8;
 162 |     unsafe { ptr.add(index) } // <- Safe4U (add): The byte offset `count * size_of::<T>()`, computed without wrapping around, must fit in an `isize`. (+3 more No checks for this API in the raw result.)
 163 | }
     | // ...
 164 | }
```

**Analysis.** The typed index can imply an offset outside the backing allocation. RuKLEE reproduced the pointer-range violation. [`step2-core-rule-429` at `src/backtest/data/mod.rs:162:18`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/hftbacktest-0.4.0/src-backtest-data-mod-rs-162-18/step2-core-rule-429/result.json)

#### TP 19 — `new`

- **Crate** `hftbacktest-0.4.0`
- **Safe4U ID** `hftbacktest-0.4.0/src/utils/aligned.rs/new/37`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 64, 65. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/hftbacktest-0.4.0/src/utils/aligned.rs#L38) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/hftbacktest-0.4.0/full-matrix-results.json)

```text
// src/utils/aligned.rs
  14 | pub struct AlignedArray<T, const ALIGNMENT: usize> {
  15 |     ptr: NonNull<[T]>,
  16 |     len: usize,
  17 | }

  30 | impl<T, const ALIGNMENT: usize> AlignedArray<T, ALIGNMENT> {
     | // ...
  38 | pub fn new(len: usize) -> Self {
  39 |     if len == 0 {
  40 |         panic!("`len` cannot be zero.");
  41 |     } else {
  42 |         assert!(
  43 |             len * size_of::<T>() <= Self::MAX_CAPACITY,
  44 |             "`len * size_of::<T>()` cannot exceed isize::MAX - (ALIGNMENT - 1)"
  45 |         );
  46 |         let ptr = unsafe {
  47 |             let layout =
  48 |                 alloc::Layout::from_size_align_unchecked(len * size_of::<T>(), ALIGNMENT); // <- Safe4U (from_size_align_unchecked): `size` and `align` must satisfy `Layout::from_size_align`'s preconditions.
  49 |             let ptr = alloc::alloc(layout); // <- Safe4U (alloc): `layout` must satisfy the safety requirements of `GlobalAlloc::alloc`.
  50 |             if ptr.is_null() {
  51 |                 alloc::handle_alloc_error(layout);
  52 |             }
  53 |             NonNull::new_unchecked(slice_from_raw_parts_mut(ptr as *mut T, len))
  54 |         };
  55 |         Self { ptr, len }
  56 |     }
  57 | }
     | // ...
 106 | }
```

**Analysis.** The records reproduce two separate failures: an invalid allocation layout and a zero-size request to alloc. [`step2-supplement-13` at `src/utils/aligned.rs:48:21`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/hftbacktest-0.4.0/src-utils-aligned-rs-48-21/step2-supplement-13/result.json) · [`step2-alloc-rule-946` at `src/utils/aligned.rs:49:27`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/hftbacktest-0.4.0/src-utils-aligned-rs-49-27/step2-alloc-rule-946/result.json)

### i_tree-0.9.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/i_tree-0.9.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/i_tree-0.9.0/run.log)

#### TP 20 — `node`

- **Crate** `i_tree-0.9.0`
- **Safe4U ID** `i_tree-0.9.0/src/tree.rs/node/62`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 71. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/i_tree-0.9.0/src/tree.rs#L63) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/i_tree-0.9.0/full-matrix-results.json)

```text
// src/tree.rs
   5 | pub struct Tree<T> {
   6 |     pub store: Store<T>,
   7 |     pub root: u32,
   8 |     nil_index: u32,
   9 | }

  11 | impl<T: Clone + PartialEq + Eq + PartialOrd + Ord> Tree<T> {
     | // ...
  63 | pub fn node(&self, index: u32) -> &Node<T> {
  64 |     unsafe {
  65 |         self.store.buffer.get_unchecked(index as usize) // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  66 |     }
  67 | }
     | // ...
 665 | }
```

**Analysis.** The public safe accessor forwards its index to unchecked access on the node storage.

#### TP 21 — `mut_node`

- **Crate** `i_tree-0.9.0`
- **Safe4U ID** `i_tree-0.9.0/src/tree.rs/mut_node/69`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 70. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/i_tree-0.9.0/src/tree.rs#L70) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/i_tree-0.9.0/full-matrix-results.json)

```text
// src/tree.rs
   5 | pub struct Tree<T> {
   6 |     pub store: Store<T>,
   7 |     pub root: u32,
   8 |     nil_index: u32,
   9 | }

  11 | impl<T: Clone + PartialEq + Eq + PartialOrd + Ord> Tree<T> {
     | // ...
  70 | pub fn mut_node(&mut self, index: u32) -> &mut Node<T> {
  71 |     unsafe {
  72 |         self.store.buffer.get_unchecked_mut(index as usize) // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
  73 |     }
  74 | }
     | // ...
 665 | }
```

**Analysis.** The public safe accessor forwards its index to unchecked access on the node storage.

### i_triangle-0.26.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/i_triangle-0.26.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/i_triangle-0.26.0/run.log)

#### TP 22 — `neighbor_by_order`

- **Crate** `i_triangle-0.26.0`
- **Safe4U ID** `i_triangle-0.26.0/src/delaunay/triangle.rs/neighbor_by_order/10`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 74. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/i_triangle-0.26.0/src/delaunay/triangle.rs#L11) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/i_triangle-0.26.0/full-matrix-results.json)

```text
// src/delaunay/triangle.rs
   4 | pub struct DTriangle {
   5 |     pub index: usize,
   6 |     pub vertices: [DVertex; 3],
   7 |     pub neighbors: [usize; 3],
   8 | }

  10 | impl DTriangle {
     | // ...
  11 | pub fn neighbor_by_order(&self, order: usize) -> usize {
  12 |     unsafe {
  13 |         *self.neighbors.get_unchecked(order) // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  14 |     }
  15 | }
     | // ...
 124 | }
```

**Analysis.** The public safe accessor uses an unconstrained order to index a three-element array without checking.

#### TP 23 — `vertex_by_order`

- **Crate** `i_triangle-0.26.0`
- **Safe4U ID** `i_triangle-0.26.0/src/delaunay/triangle.rs/vertex_by_order/16`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 75. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/i_triangle-0.26.0/src/delaunay/triangle.rs#L17) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/i_triangle-0.26.0/full-matrix-results.json)

```text
// src/delaunay/triangle.rs
   4 | pub struct DTriangle {
   5 |     pub index: usize,
   6 |     pub vertices: [DVertex; 3],
   7 |     pub neighbors: [usize; 3],
   8 | }

  10 | impl DTriangle {
     | // ...
  17 | pub fn vertex_by_order(&self, order: usize) -> DVertex {
  18 |     unsafe {
  19 |         *self.vertices.get_unchecked(order) // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  20 |     }
  21 | }
     | // ...
 124 | }
```

**Analysis.** The public safe accessor uses an unconstrained order to index a three-element array without checking.

#### TP 24 — `build`

- **Crate** `i_triangle-0.26.0`
- **Safe4U ID** `i_triangle-0.26.0/src/delaunay/delaunay.rs/build/56`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 72, 73. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/i_triangle-0.26.0/src/delaunay/delaunay.rs#L57) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/i_triangle-0.26.0/full-matrix-results.json)

```text
// src/delaunay/delaunay.rs
   9 | pub struct Delaunay {
  10 |     pub triangles: Vec<DTriangle>,
  11 | }

  13 | impl Delaunay {
     | // ...
  57 | pub(crate) fn build(&mut self) {
  58 |     let count = self.triangles.len();
  59 |     let mut visit_marks = vec![false; count];
     | // ...
  62 |     let mut visit_index = 0;
     | // ...
  71 |         while j < origin.len() {
  72 |             let i = origin[j];
  73 |             j += 1;
  75 |             let mut triangle = *unsafe { self.triangles.get_unchecked(i) }; // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  76 |             unsafe {
  77 |                 *visit_marks.get_unchecked_mut(i) = true; // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
  78 |             }
  79 |             for k in 0..3 {
  80 |                 let neighbor_index = triangle.neighbor_by_order(k);
  81 |                 if neighbor_index.is_nil() {
  82 |                     continue;
  83 |                 }
  84 |                 let neighbor = *unsafe { self.triangles.get_unchecked(neighbor_index) }; // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  85 |                 if self.swap(triangle, neighbor) {
  86 |                     triangle = *unsafe { self.triangles.get_unchecked(triangle.index) }; // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  87 |                     let neighbor = unsafe { self.triangles.get_unchecked(neighbor_index) }; // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  89 |                     let tna = triangle.na();
  90 |                     if tna.is_not_nil() && tna != neighbor.index {
  91 |                         buffer.push(tna);
     | // ...
 122 |         if buffer.is_empty() && visit_index < count {
 123 |             visit_index += 1;
 124 |             while visit_index < count {
 125 |                 let is_visited = unsafe { *visit_marks.get_unchecked(visit_index) }; // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
 126 |                 if !is_visited {
 127 |                     buffer.push(visit_index);
 128 |                     break;
 129 |                 }
     | // ...
 137 |     }
 138 | }
     | // ...
 316 | }
```

**Analysis.** The traversal depends on valid triangle and neighbor indices. RuKLEE reproduced out-of-bounds unchecked reads and a mutable lookup. [`step2-supplement-1` at `src/delaunay/delaunay.rs:75:46` (representative of 2 records)](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/i_triangle-0.26.0/src-delaunay-delaunay-rs-75-46/step2-supplement-1/result.json) · [`step2-supplement-7` at `src/delaunay/delaunay.rs:77:22`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/i_triangle-0.26.0/src-delaunay-delaunay-rs-77-22/step2-supplement-7/result.json)

#### TP 25 — `new`

- **Crate** `i_triangle-0.26.0`
- **Safe4U ID** `i_triangle-0.26.0/src/monotone/mslice_buffer.rs/new/37`
- **RuKLEE** **Outside the 188-row match set, included among the additional 27 RuKLEE TP reports.** Safe4U lists 76.
- **Additional 27 check** **Included in RuKLEE’s additional 27 TP reports**, reference row 76. Row 76 archive context — Archived full matrix records `low-confidence-sat` at lines 44–45 and `verified` at line 48. [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/i_triangle-0.26.0/src/monotone/mslice_buffer.rs#L38)

```text
// src/monotone/mslice_buffer.rs
   5 | pub(crate) struct MSlice {
   6 |     a: usize,
   7 |     b: usize
   8 | }

  31 | pub(crate) struct MSliceBuffer {
  32 |     vertex_count: usize,
  33 |     edges: Vec<Edge>,
  34 |     vertex_marks: Vec<bool>,
  35 | }

  37 | impl MSliceBuffer {
     | // ...
  38 | pub(crate) fn new(vertex_count: usize, slices: &[MSlice]) -> Self {
  39 |     let mut vertex_marks = vec![false; vertex_count];
  40 |     let mut edges = vec![Edge::EMPTY; slices.len()];
  42 |     for (i, slice) in slices.iter().enumerate() {
  43 |         unsafe {
  44 |             *vertex_marks.get_unchecked_mut(slice.a) = true; // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
  45 |             *vertex_marks.get_unchecked_mut(slice.b) = true; // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
  47 |             let id = Self::id(vertex_count, slice.a, slice.b);
  48 |             *edges.get_unchecked_mut(i) = Edge { id, edge: NIL_INDEX, triangle: NIL_INDEX }; // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
  49 |         }
  50 |     }
  52 |     edges.sort_by(|a, b| a.id.cmp(&b.id));
  54 |     Self {
  55 |         vertex_count,
  56 |         edges,
  57 |         vertex_marks
  58 |     }
  59 | }
     | // ...
 124 | }
```

**Analysis.** The two vertex marks depend on slice endpoints `slice.a`, `slice.b` being below `vertex_count`. The matrix records low-confidence SAT for those accesses and verified for the enumerated edge access. [Archived matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/i_triangle-0.26.0/full-matrix-results.json)

### jh-0.1.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/jh-0.1.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/jh-0.1.0/run.log)

#### TP 26 — `f8_impl`

- **Crate** `jh-0.1.0`
- **Safe4U ID** `jh-0.1.0/src/compressor.rs/f8_impl/97`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 77, 78.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jh-0.1.0/src/compressor.rs#L98) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/jh-0.1.0/full-matrix-results.json)

```text
// src/compressor.rs
  98 | pub fn f8_impl<M: Machine>(mach: M, state: &mut [vec128_storage; 8], data: *const u8) {
  99 |     #[allow(clippy::cast_ptr_alignment)]
 100 |     let data = data as *const M::u128x1;
 101 |     let mut y = X8::<M>(
 102 |         mach.unpack(state[0]),
 103 |         mach.unpack(state[1]),
 104 |         mach.unpack(state[2]),
     | // ...
 108 |         mach.unpack(state[6]),
 109 |         mach.unpack(state[7]),
 110 |     );
 111 |     unsafe {
 112 |         y.0 ^= ptr::read_unaligned(data); // <- Safe4U (read_unaligned): `src` must be valid for reads. (+2 more No checks for this API in the raw result.)
 113 |         y.1 ^= ptr::read_unaligned(data.offset(1)); // <- Safe4U (read_unaligned): `src` must be valid for reads. (+2 more No checks for this API in the raw result.) | Safe4U (offset): If the computed offset is non-zero, `self` must be derived from a pointer to some allocated object. (+1 more No checks for this API in the raw result.)
 114 |         y.2 ^= ptr::read_unaligned(data.offset(2)); // <- Safe4U (read_unaligned): `src` must be valid for reads. (+2 more No checks for this API in the raw result.) | Safe4U (offset): If the computed offset is non-zero, `self` must be derived from a pointer to some allocated object. (+1 more No checks for this API in the raw result.)
 115 |         y.3 ^= ptr::read_unaligned(data.offset(3)); // <- Safe4U (read_unaligned): `src` must be valid for reads. (+2 more No checks for this API in the raw result.) | Safe4U (offset): If the computed offset is non-zero, `self` must be derived from a pointer to some allocated object. (+1 more No checks for this API in the raw result.)
 116 |     }
 117 |     for rc in crate::consts::E8_BITSLICE_ROUNDCONSTANT.chunks_exact(7) {
 118 |         unroll7!(j, {
 119 |             y = ss(y, unsafe { X2Bytes::<M> { bytes: rc[j] }.x2 });
     | // ...
 131 |             y = X8(y.0, f(y.1), y.2, f(y.3), y.4, f(y.5), y.6, f(y.7));
 132 |         });
 133 |     }
 134 |     unsafe {
 135 |         y.4 ^= ptr::read_unaligned(data); // <- Safe4U (read_unaligned): `src` must be valid for reads. (+2 more No checks for this API in the raw result.)
 136 |         y.5 ^= ptr::read_unaligned(data.offset(1)); // <- Safe4U (read_unaligned): `src` must be valid for reads. (+2 more No checks for this API in the raw result.) | Safe4U (offset): If the computed offset is non-zero, `self` must be derived from a pointer to some allocated object. (+1 more No checks for this API in the raw result.)
 137 |         y.6 ^= ptr::read_unaligned(data.offset(2)); // <- Safe4U (read_unaligned): `src` must be valid for reads. (+2 more No checks for this API in the raw result.) | Safe4U (offset): If the computed offset is non-zero, `self` must be derived from a pointer to some allocated object. (+1 more No checks for this API in the raw result.)
 138 |         y.7 ^= ptr::read_unaligned(data.offset(3)); // <- Safe4U (read_unaligned): `src` must be valid for reads. (+2 more No checks for this API in the raw result.) | Safe4U (offset): If the computed offset is non-zero, `self` must be derived from a pointer to some allocated object. (+1 more No checks for this API in the raw result.)
 139 |     }
 140 |     *state = [
 141 |         y.0.into(),
 142 |         y.1.into(),
     | // ...
 149 |     ];
 150 | }
```

**Analysis.** **Reviewed verdict — TP.** lib.rs publicly re-exports `f8_impl` even though `compressor` module is private. Its safe signature accepts an arbitrary data pointer, without checking the 64-byte input block. A caller can supply a pointer to a one-byte initialized array with valid machine and state values. The first 16-byte read already exceeds that allocation. With a 16-byte allocation the first read can succeed, while later word offsets/reads exceed it. This is an actual read-validity defect with a public safe entry, regardless of the archive’s unconfirmed candidate status.

**Supporting source.** [src/lib.rs line 40](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jh-0.1.0/src/lib.rs#L40)

### jomini-0.27.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/jomini-0.27.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/jomini-0.27.0/run.log)

#### TP 27 — `advance`

- **Crate** `jomini-0.27.0`
- **Safe4U ID** `jomini-0.27.0/src/buffer.rs/advance/43`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 79. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jomini-0.27.0/src/buffer.rs#L44) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/jomini-0.27.0/full-matrix-results.json)

```text
// src/buffer.rs
   5 | pub struct BufferWindow {
   6 |     pub buf: Box<[u8]>,
   8 |     start_buf: *const u8,
     | // ...
  11 |     pub start: *const u8,
     | // ...
  14 |     pub end: *const u8,
     | // ...
  17 |     pub prior_reads: usize,
  18 | }

  25 | impl BufferWindow {
     | // ...
  44 | pub fn advance(&mut self, amt: usize) {
  45 |     let ptr = unsafe { self.start.add(amt) }; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+2 more No checks for this API in the raw result.)
  46 |     debug_assert!((self.start..=self.end).contains(&ptr));
  47 |     self.start = ptr;
  48 | }
     | // ...
 112 | }
```

**Analysis.** `BufferWindow::advance` is a `pub fn` in the crate-private `buffer` module and qualifies as TP under the function-level counting rule. It computes `self.start.add(amt)` before checking the result. If `amt` takes the pointer beyond the end of its allocation, the addition itself causes undefined behavior, even in a debug build. The archived RuKLEE symbolic rerun confirmed a violation at that operation.

#### TP 28 — `window`

- **Crate** `jomini-0.27.0`
- **Safe4U ID** `jomini-0.27.0/src/buffer.rs/window/50`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 84. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jomini-0.27.0/src/buffer.rs#L51) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/jomini-0.27.0/full-matrix-results.json)

```text
// src/buffer.rs
   5 | pub struct BufferWindow {
   6 |     pub buf: Box<[u8]>,
   8 |     start_buf: *const u8,
     | // ...
  11 |     pub start: *const u8,
     | // ...
  14 |     pub end: *const u8,
     | // ...
  17 |     pub prior_reads: usize,
  18 | }

  25 | impl BufferWindow {
     | // ...
  51 | pub fn window(&self) -> &[u8] {
  52 |     unsafe { std::slice::from_raw_parts(self.start, self.window_len()) } // <- Safe4U (from_raw_parts): `data` must be non-null and properly aligned, including for zero-length slices and slices of zero-sized types. (+1 more No checks for this API in the raw result.)
  53 | }
     | // ...
 112 | }
```

**Analysis.** Raw slice construction relies on valid window metadata. RuKLEE reproduced non-nullness and single-allocation violations. The separate isize size bound remains unconfirmed. [`step2-core-rule-863` at `src/buffer.rs:52:18`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/jomini-0.27.0/src-buffer-rs-52-18/step2-core-rule-863/result.json) · [`step2-core-rule-866` at `src/buffer.rs:52:18`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/jomini-0.27.0/src-buffer-rs-52-18/step2-core-rule-866/result.json)

#### TP 29 — `get`

- **Crate** `jomini-0.27.0`
- **Safe4U ID** `jomini-0.27.0/src/buffer.rs/get/70`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 83. Safe4U-only rows for this alert: 82. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **Included in RuKLEE’s additional 27 TP reports**, reference row 82. Row 82 archive context — Archived full matrix records `reached` at `src/buffer.rs:74`. [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jomini-0.27.0/src/buffer.rs#L71) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/jomini-0.27.0/full-matrix-results.json)

```rust
// std::ops::Range
pub struct Range<Idx> {
    pub start: Idx,
    pub end: Idx,
}
```

```text
// src/buffer.rs
   5 | pub struct BufferWindow {
   6 |     pub buf: Box<[u8]>,
   8 |     start_buf: *const u8,
     | // ...
  11 |     pub start: *const u8,
     | // ...
  14 |     pub end: *const u8,
     | // ...
  17 |     pub prior_reads: usize,
  18 | }

  25 | impl BufferWindow {
     | // ...
  71 | pub fn get(&self, range: Range<*const u8>) -> Scalar {
  72 |     debug_assert!(range.start >= self.start_buf);
  73 |     debug_assert!(range.end <= self.end);
  74 |     let len = unsafe { range.end.offset_from(range.start) as usize }; // <- Safe4U (offset_from): `self` and `origin` must either point to the same address, or both be derived from a pointer to the same allocated object with the memory range between them in bounds of that object. (+1 more No checks for this API in the raw result.)
  75 |     let sl = unsafe { std::slice::from_raw_parts(range.start, len) }; // <- Safe4U (from_raw_parts): `data` must be non-null and properly aligned, including for zero-length slices and slices of zero-sized types. (+6 more No checks for this API in the raw result.)
  76 |     Scalar::new(sl)
  77 | }
     | // ...
 112 | }
```

**Analysis.** `Range` allows `start > end`, which represents an empty range. Both debug assertions can pass because they check the endpoints separately. For reversed pointers within one allocation, `offset_from` returns a negative distance, which becomes an out-of-bounds slice length when cast to `usize`. RuKLEE reproduced violations at `from_raw_parts` on line 75 and reached `offset_from` on line 74 without confirming a violation there. [Rust `Range` definition](https://doc.rust-lang.org/std/ops/struct.Range.html) · [Slice readability result](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/jomini-0.27.0/src-buffer-rs-75-27/step2-core-rule-865/result.json) · [Slice allocation result](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/jomini-0.27.0/src-buffer-rs-75-27/step2-core-rule-866/result.json)

### lurk-cli-0.3.8

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/lurk-cli-0.3.8/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/lurk-cli-0.3.8/run.log)

#### TP 30 — `read_string`

- **Crate** `lurk-cli-0.3.8`
- **Safe4U ID** `lurk-cli-0.3.8/src/arch/mod.rs/read_string/69`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 86. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/lurk-cli-0.3.8/src/arch/mod.rs#L70) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/lurk-cli-0.3.8/full-matrix-results.json)

```text
// src/arch/mod.rs
  70 | pub fn read_string(pid: Pid, address: c_ulonglong) -> String {
  71 |     let mut string = String::new();
     | // ...
  73 |     let mut count = 0;
  74 |     let word_size = 8;
  76 |     'done: loop {
  77 |         let address = unsafe { (address as *mut c_void).offset(count) }; // <- Safe4U (offset): The computed byte offset `count * size_of::<T>()` must fit in an `isize` without wrapping. (+2 more No checks for this API in the raw result.)
  79 |         let res: c_long = match ptrace::read(pid, address) {
  80 |             Ok(c_long) => c_long,
  81 |             Err(_) => break 'done,
  82 |         };
  84 |         let mut bytes: Vec<u8> = vec![];
  85 |         bytes.write_i64::<LittleEndian>(res).unwrap_or_else(|err| {
  86 |             panic!("Failed to write {res} as i64 LittleEndian: {err}");
  87 |         });
  88 |         for b in bytes {
  89 |             if b == 0 {
  90 |                 break 'done;
  91 |             }
  92 |             string.push(b as char);
  93 |         }
  95 |         count += word_size;
  96 |     }
  98 |     string
  99 | }
```

**Analysis.** The scan does nonzero in-bounds pointer arithmetic on an address from a different process, without a corresponding Rust allocation in the tracer.

### memmap-0.7.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/memmap-0.7.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/memmap-0.7.0/run.log)

#### TP 31 — `flush`

- **Crate** `memmap-0.7.0`
- **Safe4U ID** `memmap-0.7.0/src/unix.rs/flush/120`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 87. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/memmap-0.7.0/src/unix.rs#L121) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/memmap-0.7.0/full-matrix-results.json)

```text
// src/unix.rs
  21 | pub struct MmapInner {
  22 |     ptr: *mut libc::c_void,
  23 |     len: usize,
  24 | }

  26 | impl MmapInner {
     | // ...
 121 | pub fn flush(&self, offset: usize, len: usize) -> io::Result<()> {
 122 |     let alignment = (self.ptr as usize + offset) % page_size();
 123 |     let offset = offset as isize - alignment as isize;
 124 |     let len = len + alignment;
 125 |     let result =
 126 |         unsafe { libc::msync(self.ptr.offset(offset), len as libc::size_t, libc::MS_SYNC) }; // <- Safe4U (offset): The computed byte offset `count * size_of::<T>()` must fit in an `isize` without wrapping. (+1 more No checks for this API in the raw result.)
 127 |     if result == 0 {
 128 |         Ok(())
 129 |     } else {
 130 |         Err(io::Error::last_os_error())
 131 |     }
 132 | }
     | // ...
 191 | }
```

**Analysis.** The safe flush-range wrapper forwards the offset without checking the mapping bounds before Unix pointer arithmetic.

#### TP 32 — `flush_async`

- **Crate** `memmap-0.7.0`
- **Safe4U ID** `memmap-0.7.0/src/unix.rs/flush_async/133`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 88. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/memmap-0.7.0/src/unix.rs#L134) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/memmap-0.7.0/full-matrix-results.json)

```text
// src/unix.rs
  21 | pub struct MmapInner {
  22 |     ptr: *mut libc::c_void,
  23 |     len: usize,
  24 | }

  26 | impl MmapInner {
     | // ...
 134 | pub fn flush_async(&self, offset: usize, len: usize) -> io::Result<()> {
 135 |     let alignment = offset % page_size();
 136 |     let aligned_offset = offset - alignment;
 137 |     let aligned_len = len + alignment;
 138 |     let result = unsafe {
 139 |         libc::msync(
 140 |             self.ptr.offset(aligned_offset as isize), // <- Safe4U (offset): The computed byte offset `count * size_of::<T>()` must fit in an `isize` without wrapping. (+1 more No checks for this API in the raw result.)
 141 |             aligned_len as libc::size_t,
 142 |             libc::MS_ASYNC,
 143 |         )
 144 |     };
 145 |     if result == 0 {
 146 |         Ok(())
 147 |     } else {
 148 |         Err(io::Error::last_os_error())
 149 |     }
 150 | }
     | // ...
 191 | }
```

**Analysis.** The safe flush-range wrapper forwards the offset without checking the mapping bounds before Unix pointer arithmetic.

### meshopt-0.3.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/meshopt-0.3.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/meshopt-0.3.0/run.log)

#### TP 33 — `simplify`

- **Crate** `meshopt-0.3.0`
- **Safe4U ID** `meshopt-0.3.0/src/simplify.rs/simplify/28`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 92. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/meshopt-0.3.0/src/simplify.rs#L29) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/full-matrix-results.json)

```text
// src/simplify.rs
  29 | pub fn simplify(
  30 |     indices: &[u32],
  31 |     vertices: &VertexDataAdapter<'_>,
  32 |     target_count: usize,
  33 |     target_error: f32,
  34 |     options: SimplifyOptions,
  35 |     result_error: Option<&mut f32>,
  36 | ) -> Vec<u32> {
  37 |     let vertex_data = vertices.reader.get_ref();
  38 |     let vertex_data = vertex_data.as_ptr().cast::<u8>();
  39 |     let positions = unsafe { vertex_data.add(vertices.position_offset) }; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+2 more No checks for this API in the raw result.)
  40 |     let mut result: Vec<u32> = vec![0; indices.len()];
  41 |     let index_count = unsafe {
  42 |         ffi::meshopt_simplify(
  43 |             result.as_mut_ptr().cast(),
  44 |             indices.as_ptr().cast(),
  45 |             indices.len(),
  46 |             positions.cast::<f32>(),
  47 |             vertices.vertex_count,
  48 |             vertices.vertex_stride,
  49 |             target_count,
  50 |             target_error,
  51 |             options.bits(),
  52 |             result_error.map_or_else(std::ptr::null_mut, |v| v as *mut _),
  53 |         )
  54 |     };
  55 |     result.resize(index_count, 0u32);
  56 |     result
  57 | }

// src/utilities.rs
 130 | pub struct VertexDataAdapter<'a> {
 131 |     pub reader: Cursor<&'a [u8]>,
 132 |     pub vertex_count: usize,
 133 |     pub vertex_stride: usize,
 134 |     pub position_offset: usize,
 135 | }
```

**Analysis.** The position pointer depends on the public offset staying within the vertex buffer. RuKLEE reproduced provenance and allocation-range violations. [`step2-core-rule-428` at `src/simplify.rs:39:30`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/src-simplify-rs-39-30/step2-core-rule-428/result.json) · [`step2-core-rule-429` at `src/simplify.rs:39:30`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/src-simplify-rs-39-30/step2-core-rule-429/result.json)

#### TP 34 — `simplify_with_locks`

- **Crate** `meshopt-0.3.0`
- **Safe4U ID** `meshopt-0.3.0/src/simplify.rs/simplify_with_locks/103`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 94. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/meshopt-0.3.0/src/simplify.rs#L104) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/full-matrix-results.json)

```text
// src/simplify.rs
 104 | pub fn simplify_with_locks(
 105 |     indices: &[u32],
 106 |     vertices: &VertexDataAdapter<'_>,
 107 |     vertex_lock: &[bool],
 108 |     target_count: usize,
 109 |     target_error: f32,
 110 |     options: SimplifyOptions,
 111 | ) -> Vec<u32> {
 112 |     let vertex_data = vertices.reader.get_ref();
 113 |     let vertex_data = vertex_data.as_ptr().cast::<u8>();
 114 |     let positions = unsafe { vertex_data.add(vertices.position_offset) }; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+1 more No checks for this API in the raw result.)
 115 |     let mut result: Vec<u32> = vec![0; indices.len()];
 116 |     let index_count = unsafe {
 117 |         ffi::meshopt_simplifyWithAttributes(
 118 |             result.as_mut_ptr().cast(),
 119 |             indices.as_ptr().cast(),
 120 |             indices.len(),
 121 |             positions.cast::<f32>(),
 122 |             vertices.vertex_count,
 123 |             vertices.vertex_stride,
 124 |             std::ptr::null(),
 125 |             0,
 126 |             std::ptr::null(),
 127 |             0,
 128 |             vertex_lock.as_ptr().cast(),
 129 |             target_count,
 130 |             target_error,
 131 |             options.bits(),
 132 |             std::ptr::null_mut(),
 133 |         )
 134 |     };
 135 |     result.resize(index_count, 0u32);
 136 |     result
 137 | }

// src/utilities.rs
 130 | pub struct VertexDataAdapter<'a> {
 131 |     pub reader: Cursor<&'a [u8]>,
 132 |     pub vertex_count: usize,
 133 |     pub vertex_stride: usize,
 134 |     pub position_offset: usize,
 135 | }
```

**Analysis.** The lock argument does not validate the public position offset. RuKLEE reproduced the allocation-range violation. [`step2-core-rule-429` at `src/simplify.rs:114:30`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/src-simplify-rs-114-30/step2-core-rule-429/result.json)

#### TP 35 — `simplify_sloppy`

- **Crate** `meshopt-0.3.0`
- **Safe4U ID** `meshopt-0.3.0/src/simplify.rs/simplify_sloppy/188`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 93. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/meshopt-0.3.0/src/simplify.rs#L189) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/full-matrix-results.json)

```text
// src/simplify.rs
 189 | pub fn simplify_sloppy(
 190 |     indices: &[u32],
 191 |     vertices: &VertexDataAdapter<'_>,
 192 |     target_count: usize,
 193 |     target_error: f32,
 194 |     result_error: Option<&mut f32>,
 195 | ) -> Vec<u32> {
 196 |     let vertex_data = vertices.reader.get_ref();
 197 |     let vertex_data = vertex_data.as_ptr().cast::<u8>();
 198 |     let positions = unsafe { vertex_data.add(vertices.position_offset) }; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+2 more No checks for this API in the raw result.)
 199 |     let mut result: Vec<u32> = vec![0; indices.len()];
 200 |     let index_count = unsafe {
 201 |         ffi::meshopt_simplifySloppy(
 202 |             result.as_mut_ptr().cast(),
 203 |             indices.as_ptr().cast(),
 204 |             indices.len(),
 205 |             positions.cast(),
 206 |             vertices.vertex_count,
 207 |             vertices.vertex_stride,
 208 |             target_count,
 209 |             target_error,
 210 |             result_error.map_or_else(std::ptr::null_mut, |v| v as *mut _),
 211 |         )
 212 |     };
 213 |     result.resize(index_count, 0u32);
 214 |     result
 215 | }

// src/utilities.rs
 130 | pub struct VertexDataAdapter<'a> {
 131 |     pub reader: Cursor<&'a [u8]>,
 132 |     pub vertex_count: usize,
 133 |     pub vertex_stride: usize,
 134 |     pub position_offset: usize,
 135 | }
```

**Analysis.** The position pointer requires the public offset to stay within the vertex buffer. RuKLEE reproduced the allocation-range violation. [`step2-core-rule-429` at `src/simplify.rs:198:30`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/src-simplify-rs-198-30/step2-core-rule-429/result.json)

#### TP 36 — `generate_shadow_indices`

- **Crate** `meshopt-0.3.0`
- **Safe4U ID** `meshopt-0.3.0/src/shadow.rs/generate_shadow_indices/8`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 91. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/meshopt-0.3.0/src/shadow.rs#L9) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/full-matrix-results.json)

```text
// src/shadow.rs
   9 | pub fn generate_shadow_indices(indices: &[u32], vertices: &VertexDataAdapter<'_>) -> Vec<u32> {
  10 |     let vertex_data = vertices.reader.get_ref();
  11 |     let vertex_data = vertex_data.as_ptr().cast::<u8>();
  12 |     let positions = unsafe { vertex_data.add(vertices.position_offset) }; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+2 more No checks for this API in the raw result.)
  13 |     let mut shadow_indices: Vec<u32> = vec![0; indices.len()];
  14 |     unsafe {
  15 |         ffi::meshopt_generateShadowIndexBuffer(
  16 |             shadow_indices.as_mut_ptr(),
  17 |             indices.as_ptr(),
  18 |             indices.len(),
  19 |             positions.cast(),
  20 |             vertices.vertex_count,
  21 |             std::mem::size_of::<f32>() * 3,
  22 |             vertices.vertex_stride,
  23 |         );
  24 |     }
  25 |     shadow_indices
  26 | }

// src/utilities.rs
 130 | pub struct VertexDataAdapter<'a> {
 131 |     pub reader: Cursor<&'a [u8]>,
 132 |     pub vertex_count: usize,
 133 |     pub vertex_stride: usize,
 134 |     pub position_offset: usize,
 135 | }
```

**Analysis.** The public offset must point into the vertex allocation. RuKLEE reproduced provenance and allocation-range violations. [`step2-core-rule-428` at `src/shadow.rs:12:30`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/src-shadow-rs-12-30/step2-core-rule-428/result.json) · [`step2-core-rule-429` at `src/shadow.rs:12:30`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/src-shadow-rs-12-30/step2-core-rule-429/result.json)

#### TP 37 — `optimize_overdraw_in_place`

- **Crate** `meshopt-0.3.0`
- **Safe4U ID** `meshopt-0.3.0/src/optimize.rs/optimize_overdraw_in_place/158`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 90. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/meshopt-0.3.0/src/optimize.rs#L159) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/full-matrix-results.json)

```text
// src/optimize.rs
 159 | pub fn optimize_overdraw_in_place(
 160 |     indices: &mut [u32],
 161 |     vertices: &VertexDataAdapter<'_>,
 162 |     threshold: f32,
 163 | ) {
 164 |     let vertex_data = vertices.reader.get_ref();
 165 |     let vertex_data = vertex_data.as_ptr().cast::<u8>();
 166 |     let positions = unsafe { vertex_data.add(vertices.position_offset) }; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+2 more No checks for this API in the raw result.)
 167 |     unsafe {
 168 |         ffi::meshopt_optimizeOverdraw(
 169 |             indices.as_mut_ptr(),
 170 |             indices.as_ptr(),
 171 |             indices.len(),
 172 |             positions.cast(),
 173 |             vertices.vertex_count,
 174 |             vertices.vertex_stride,
 175 |             threshold,
 176 |         );
 177 |     }
 178 | }

// src/utilities.rs
 130 | pub struct VertexDataAdapter<'a> {
 131 |     pub reader: Cursor<&'a [u8]>,
 132 |     pub vertex_count: usize,
 133 |     pub vertex_stride: usize,
 134 |     pub position_offset: usize,
 135 | }
```

**Analysis.** The index buffer does not establish whether the public position offset lies within the vertex allocation. RuKLEE reproduced provenance and allocation-range violations. [`step2-core-rule-428` at `src/optimize.rs:166:30`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/src-optimize-rs-166-30/step2-core-rule-428/result.json) · [`step2-core-rule-429` at `src/optimize.rs:166:30`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/src-optimize-rs-166-30/step2-core-rule-429/result.json)

#### TP 38 — `pos_ptr`

- **Crate** `meshopt-0.3.0`
- **Safe4U ID** `meshopt-0.3.0/src/utilities.rs/pos_ptr/184`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 95. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/meshopt-0.3.0/src/utilities.rs#L185) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/full-matrix-results.json)

```text
// src/utilities.rs
 130 | pub struct VertexDataAdapter<'a> {
 131 |     pub reader: Cursor<&'a [u8]>,
 132 |     pub vertex_count: usize,
 133 |     pub vertex_stride: usize,
 134 |     pub position_offset: usize,
 135 | }

 137 | impl<'a> VertexDataAdapter<'a> {
     | // ...
 185 | pub fn pos_ptr(&self) -> *const f32 {
 186 |     let vertex_data = self.reader.get_ref();
 187 |     let vertex_data = vertex_data.as_ptr().cast::<u8>();
 188 |     let positions = unsafe { vertex_data.add(self.position_offset) }; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+2 more No checks for this API in the raw result.)
 189 |     positions.cast()
 190 | }
     | // ...
 191 | }
```

**Analysis.** The public position offset can diverge from the buffer bounds established by the constructor. RuKLEE reproduced the allocation-range violation. [`step2-core-rule-429` at `src/utilities.rs:188:34`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/meshopt-0.3.0/src-utilities-rs-188-34/step2-core-rule-429/result.json)

### parsepatch-0.3.1

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/parsepatch-0.3.1/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/parsepatch-0.3.1/run.log)

#### TP 39 — `parse_numbers`

- **Crate** `parsepatch-0.3.1`
- **Safe4U ID** `parsepatch-0.3.1/src/parser.rs/parse_numbers/179`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 97.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/parsepatch-0.3.1/src/parser.rs#L180) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/parsepatch-0.3.1/full-matrix-results.json)

```text
// src/parser.rs
 114 | pub struct LineReader<'a> {
 115 |     pub buf: &'a [u8],
 116 |     line: usize,
 117 | }

 125 | impl<'a> LineReader<'a> {
     | // ...
 180 | pub fn parse_numbers(&self) -> Result<(u32, u32, u32, u32)> {
 181 |     // we know that line is beginning with "@@ -"
 182 |     let buf = unsafe { self.buf.get_unchecked(4..) }; // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
     | // ...
 185 |     let iter = &mut buf.iter();
 186 |     let old_start = iter
 187 |         .take_while(|&&c| c.is_ascii_digit())
 188 |         .fold(0, |r, &c| r * 10 + u32::from(c - b'0'));
 190 |     let c = *iter
 191 |         .next()
 192 |         .ok_or_else(|| ParsepatchError::InvalidHunkHeader(self.get_line()))?;
 193 |     let old_lines = if c.is_ascii_digit() {
 194 |         iter.take_while(|&&c| c.is_ascii_digit())
 195 |             .fold(u32::from(c - b'0'), |r, &c| r * 10 + u32::from(c - b'0'))
 196 |     } else {
 197 |         1
 198 |     };
 200 |     if c != b'+' {
 201 |         iter.find(|&&c| c == b'+');
 202 |     }
 204 |     let new_start = iter
 205 |         .take_while(|&&c| c.is_ascii_digit())
 206 |         .fold(0, |r, &c| r * 10 + u32::from(c - b'0'));
 208 |     let c = *iter
 209 |         .next()
 210 |         .ok_or_else(|| ParsepatchError::InvalidHunkHeader(self.get_line()))?;
 211 |     let new_lines = if c.is_ascii_digit() {
 212 |         iter.take_while(|&&c| c.is_ascii_digit())
 213 |             .fold(u32::from(c - b'0'), |r, &c| r * 10 + u32::from(c - b'0'))
 214 |     } else {
 215 |         1
 216 |     };
 218 |     Ok((old_start, old_lines, new_start, new_lines))
 219 | }
     | // ...
 292 | }
```

**Analysis.** `LineReader::buf` is public, so code with a mutable `LineReader` can replace it with a slice shorter than four bytes. `parse_numbers` calls `self.buf.get_unchecked(4..)` without checking `self.buf.len() >= 4`. At exactly four bytes the suffix is empty and in bounds. RuKLEE recorded a bounds candidate without a passing rerun. [`step2-supplement-3` at `src/parser.rs:182:28`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/parsepatch-0.3.1/src-parser-rs-182-28/step2-supplement-3/result.json)

### ptr_hash-0.1.1

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/ptr_hash-0.1.1/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/ptr_hash-0.1.1/run.log)

#### TP 40 — `prefetch_index`

- **Crate** `ptr_hash-0.1.1`
- **Safe4U ID** `ptr_hash-0.1.1/src/util.rs/prefetch_index/9`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 99. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/ptr_hash-0.1.1/src/util.rs#L10) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/ptr_hash-0.1.1/full-matrix-results.json)

```text
// src/util.rs
  10 | pub fn prefetch_index<T>(s: &[T], index: usize) {
  11 |     let ptr = unsafe { s.as_ptr().add(index) as *const u64 }; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+2 more No checks for this API in the raw result.)
  12 |     #[cfg(target_arch = "x86_64")]
  13 |     unsafe {
  14 |         std::arch::x86_64::_mm_prefetch(ptr as *const i8, std::arch::x86_64::_MM_HINT_T0);
  15 |     }
  16 |     #[cfg(target_arch = "x86")]
  17 |     unsafe {
  18 |         std::arch::x86::_mm_prefetch(ptr as *const i8, std::arch::x86::_MM_HINT_T0);
  19 |     }
  20 |     #[cfg(target_arch = "aarch64")]
  21 |     unsafe {
     | // ...
  24 |     }
  25 |     #[cfg(not(any(target_arch = "x86_64", target_arch = "x86", target_arch = "aarch64")))]
  26 |     {
     | // ...
  28 |     }
  29 | }
```

**Analysis.** The public safe function calls pointer add for an unconstrained index without bounding it against the slice.

#### TP 41 — `index`

- **Crate** `ptr_hash-0.1.1`
- **Safe4U ID** `ptr_hash-0.1.1/src/tiny_ef.rs/index/33`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 98. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/ptr_hash-0.1.1/src/tiny_ef.rs#L34) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/ptr_hash-0.1.1/full-matrix-results.json)

```text
// src/tiny_ef.rs
  18 | pub struct TinyEf<E = Vec<TinyEfUnit>> {
  19 |     ef: E,
  20 | }

  33 | impl<E: AsRef<[TinyEfUnit]>> TinyEf<E> {
     | // ...
  34 | pub fn index(&self, index: usize) -> u64 {
  35 |     // Note: This division is inlined by the compiler.
  36 |     unsafe { (*self.ef.as_ref().get_unchecked(index / L)).get(index % L) } // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  37 | }
     | // ...
  44 | }
```

**Analysis.** The public safe index method does not check the computed chunk index before get_unchecked.

### revm-interpreter-10.0.3

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/revm-interpreter-10.0.3/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/revm-interpreter-10.0.3/run.log)

#### TP 42 — `load_eof_code`

- **Crate** `revm-interpreter-10.0.3`
- **Safe4U ID** `revm-interpreter-10.0.3/src/interpreter.rs/load_eof_code/125`
- **RuKLEE** **Outside the 188-row match set, included among the additional 27 RuKLEE TP reports.** Safe4U lists 128.
- **Additional 27 check** **Included in RuKLEE’s additional 27 TP reports**, reference row 128. Row 128 archive context — Archived full matrix records `low-confidence-sat` at `src/interpreter.rs:135`. [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/interpreter.rs#L126)

```text
// src/interpreter.rs
  23 | pub struct Interpreter {
  24 |     /// The current instruction pointer.
  25 |     pub instruction_pointer: *const u8,
  26 |     /// The gas state.
  27 |     pub gas: Gas,
  28 |     /// Contract information and invoking data
  29 |     pub contract: Contract,
  30 |     /// The execution control flag. If this is not set to `Continue`, the interpreter will stop
  31 |     /// execution.
  32 |     pub instruction_result: InstructionResult,
  33 |     /// Currently run Bytecode that instruction result will point to.
  34 |     /// Bytecode is owned by the contract.
  35 |     pub bytecode: Bytes,
  36 |     /// Whether we are Interpreting the Ethereum Object Format (EOF) bytecode.
  37 |     /// This is local field that is set from `contract.is_eof()`.
  38 |     pub is_eof: bool,
  39 |     /// Is init flag for eof create
  40 |     pub is_eof_init: bool,
  41 |     /// Shared memory.
  42 |     ///
  43 |     /// Note: This field is only set while running the interpreter loop.
  44 |     /// Otherwise it is taken and replaced with empty shared memory.
  45 |     pub shared_memory: SharedMemory,
  46 |     /// Stack.
  47 |     pub stack: Stack,
  48 |     /// EOF function stack.
  49 |     pub function_stack: FunctionStack,
  50 |     /// The return data buffer for internal calls.
  51 |     /// It has multi usage:
  52 |     ///
  53 |     /// * It contains the output bytes of call sub call.
  54 |     /// * When this interpreter finishes execution it contains the output bytes of this contract.
  55 |     pub return_data_buffer: Bytes,
  56 |     /// Whether the interpreter is in "staticcall" mode, meaning no state changes can happen.
  57 |     pub is_static: bool,
  58 |     /// Actions that the EVM should do.
  59 |     ///
  60 |     /// Set inside CALL or CREATE instructions and RETURN or REVERT instructions. Additionally those instructions will set
  61 |     /// InstructionResult to CallOrCreate/Return/Revert so we know the reason.
  62 |     pub next_action: InterpreterAction,
  63 | }

  71 | impl Interpreter {
     | // ...
 126 | pub(crate) fn load_eof_code(&mut self, idx: usize, pc: usize) {
     | // ...
 128 |     let Bytecode::Eof(eof) = &self.contract.bytecode else {
 129 |         panic!("Expected EOF code section")
 130 |     };
 131 |     let Some(code) = eof.body.code(idx) else {
 132 |         panic!("Code not found")
 133 |     };
 134 |     self.bytecode = code.clone();
 135 |     self.instruction_pointer = unsafe { self.bytecode.as_ptr().add(pc) }; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+2 more No checks for this API in the raw result.)
 136 | }
     | // ...
 409 | }
```

**Analysis.** `eof.body.code(idx)` checks that section `idx` exists. Its bytes become `self.bytecode`, but `pc` is a separate byte offset. `self.bytecode.as_ptr().add(pc)` relies on the caller to keep the result within the backing allocation or one byte past its end. RuKLEE found satisfiable violation queries at line 135, but both had `has_certain_symbol: false`, so the run classified them as `low-confidence-sat` and excluded them from its violation count. The archived matrix does not identify which value or path condition caused the uncertainty. [Archived matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/revm-interpreter-10.0.3/full-matrix-results.json) · [RuKLEE reporting criteria](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/dev/run-all-crates.md)

#### TP 43 — `program_counter`

- **Crate** `revm-interpreter-10.0.3`
- **Safe4U ID** `revm-interpreter-10.0.3/src/interpreter.rs/program_counter/339`
- **RuKLEE** **Outside the 188-row match set, included among the additional 27 RuKLEE TP reports.** Safe4U lists 129.
- **Additional 27 check** **Included in RuKLEE’s additional 27 TP reports**, reference row 129. Row 129 archive context — Archived full matrix records `reached` at `src/interpreter.rs:343`. [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/interpreter.rs#L340)

```text
// src/interpreter.rs
  23 | pub struct Interpreter {
  24 |     /// The current instruction pointer.
  25 |     pub instruction_pointer: *const u8,
  26 |     /// The gas state.
  27 |     pub gas: Gas,
  28 |     /// Contract information and invoking data
  29 |     pub contract: Contract,
  30 |     /// The execution control flag. If this is not set to `Continue`, the interpreter will stop
  31 |     /// execution.
  32 |     pub instruction_result: InstructionResult,
  33 |     /// Currently run Bytecode that instruction result will point to.
  34 |     /// Bytecode is owned by the contract.
  35 |     pub bytecode: Bytes,
  36 |     /// Whether we are Interpreting the Ethereum Object Format (EOF) bytecode.
  37 |     /// This is local field that is set from `contract.is_eof()`.
  38 |     pub is_eof: bool,
  39 |     /// Is init flag for eof create
  40 |     pub is_eof_init: bool,
  41 |     /// Shared memory.
  42 |     ///
  43 |     /// Note: This field is only set while running the interpreter loop.
  44 |     /// Otherwise it is taken and replaced with empty shared memory.
  45 |     pub shared_memory: SharedMemory,
  46 |     /// Stack.
  47 |     pub stack: Stack,
  48 |     /// EOF function stack.
  49 |     pub function_stack: FunctionStack,
  50 |     /// The return data buffer for internal calls.
  51 |     /// It has multi usage:
  52 |     ///
  53 |     /// * It contains the output bytes of call sub call.
  54 |     /// * When this interpreter finishes execution it contains the output bytes of this contract.
  55 |     pub return_data_buffer: Bytes,
  56 |     /// Whether the interpreter is in "staticcall" mode, meaning no state changes can happen.
  57 |     pub is_static: bool,
  58 |     /// Actions that the EVM should do.
  59 |     ///
  60 |     /// Set inside CALL or CREATE instructions and RETURN or REVERT instructions. Additionally those instructions will set
  61 |     /// InstructionResult to CallOrCreate/Return/Revert so we know the reason.
  62 |     pub next_action: InterpreterAction,
  63 | }

  71 | impl Interpreter {
     | // ...
 340 | pub fn program_counter(&self) -> usize {
     | // ...
 343 |     unsafe { self.instruction_pointer.offset_from(self.bytecode.as_ptr()) as usize } // <- Safe4U (offset_from): The absolute byte distance between `self` and `origin`, computed as mathematical integers without wrapping, must not exceed `isize::MAX`.
 344 | }
     | // ...
 409 | }
```

**Analysis.** `program_counter()` computes the byte distance from `self.bytecode.as_ptr()` to `self.instruction_pointer`. For different addresses, `offset_from` requires both pointers to belong to the same allocation and the distance to fit in `isize`. Both fields are public, so safe code can change them independently and break the same-allocation invariant. At line 343, RuKLEE recorded `reached` for rules 415 and 416, which cover allocation and element-distance constraints, and exported `violation: false` for both. Neither rule explicitly checks the `isize` distance bound in the Safe4U alert. [Archived matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/revm-interpreter-10.0.3/full-matrix-results.json#L4635) · [Exported verdicts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/revm-interpreter-10.0.3/violations.json#L979)

#### TP 44 — `push`

- **Crate** `revm-interpreter-10.0.3`
- **Safe4U ID** `revm-interpreter-10.0.3/src/instructions/stack.rs/push/24`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 125, 126. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/instructions/stack.rs#L25) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/revm-interpreter-10.0.3/full-matrix-results.json)

```text
// src/instructions/stack.rs
  25 | pub fn push<const N: usize, H: Host + ?Sized>(interpreter: &mut Interpreter, _host: &mut H) {
  26 |     gas!(interpreter, gas::VERYLOW);
     | // ...
  29 |     let ip = interpreter.instruction_pointer;
  30 |     if let Err(result) = interpreter
  31 |         .stack
  32 |         .push_slice(unsafe { core::slice::from_raw_parts(ip, N) }) // <- Safe4U (from_raw_parts): `data` must be non-null and properly aligned, including for zero-length slices and slices of zero-sized types. (+2 more No checks for this API in the raw result.)
  33 |     {
  34 |         interpreter.instruction_result = result;
  35 |         return;
  36 |     }
  37 |     interpreter.instruction_pointer = unsafe { ip.add(N) }; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing. (+1 more No checks for this API in the raw result.)
  38 | }

// src/interpreter.rs
  23 | pub struct Interpreter {
  24 |     /// The current instruction pointer.
  25 |     pub instruction_pointer: *const u8,
  26 |     /// The gas state.
  27 |     pub gas: Gas,
  28 |     /// Contract information and invoking data
  29 |     pub contract: Contract,
  30 |     /// The execution control flag. If this is not set to `Continue`, the interpreter will stop
  31 |     /// execution.
  32 |     pub instruction_result: InstructionResult,
  33 |     /// Currently run Bytecode that instruction result will point to.
  34 |     /// Bytecode is owned by the contract.
  35 |     pub bytecode: Bytes,
  36 |     /// Whether we are Interpreting the Ethereum Object Format (EOF) bytecode.
  37 |     /// This is local field that is set from `contract.is_eof()`.
  38 |     pub is_eof: bool,
  39 |     /// Is init flag for eof create
  40 |     pub is_eof_init: bool,
  41 |     /// Shared memory.
  42 |     ///
  43 |     /// Note: This field is only set while running the interpreter loop.
  44 |     /// Otherwise it is taken and replaced with empty shared memory.
  45 |     pub shared_memory: SharedMemory,
  46 |     /// Stack.
  47 |     pub stack: Stack,
  48 |     /// EOF function stack.
  49 |     pub function_stack: FunctionStack,
  50 |     /// The return data buffer for internal calls.
  51 |     /// It has multi usage:
  52 |     ///
  53 |     /// * It contains the output bytes of call sub call.
  54 |     /// * When this interpreter finishes execution it contains the output bytes of this contract.
  55 |     pub return_data_buffer: Bytes,
  56 |     /// Whether the interpreter is in "staticcall" mode, meaning no state changes can happen.
  57 |     pub is_static: bool,
  58 |     /// Actions that the EVM should do.
  59 |     ///
  60 |     /// Set inside CALL or CREATE instructions and RETURN or REVERT instructions. Additionally those instructions will set
  61 |     /// InstructionResult to CallOrCreate/Return/Revert so we know the reason.
  62 |     pub next_action: InterpreterAction,
  63 | }
```

**Analysis.** The immediate slice must fit in the active bytecode allocation. RuKLEE reproduced the slice-containment failure. Advancing the pointer remains an unconfirmed candidate. [`step2-core-rule-866` at `src/instructions/stack.rs:32:30`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/revm-interpreter-10.0.3/src-instructions-stack-rs-32-30/step2-core-rule-866/result.json)

#### TP 45 — `rjump`

- **Crate** `revm-interpreter-10.0.3`
- **Safe4U ID** `revm-interpreter-10.0.3/src/instructions/control.rs/rjump/7`
- **RuKLEE** **Outside the 188-row match set, included among the additional 27 RuKLEE TP reports.** Safe4U lists 122. The archived full matrix does report a violation at a matching operation.
- **Additional 27 check** **Included in RuKLEE’s additional 27 TP reports**, reference row 122. Row 122 archive context — Run discrepancy. The archived full matrix records a violation at `src/instructions/control.rs:14`. The documented comparison used a separate list1-specific run, whose artifacts are unavailable in this checkout. [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/instructions/control.rs#L8) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/revm-interpreter-10.0.3/full-matrix-results.json)

```text
// src/instructions/control.rs
   8 | pub fn rjump<H: Host + ?Sized>(interpreter: &mut Interpreter, _host: &mut H) {
   9 |     require_eof!(interpreter);
  10 |     gas!(interpreter, gas::BASE);
  11 |     let offset = unsafe { read_i16(interpreter.instruction_pointer) } as isize;
     | // ...
  14 |     interpreter.instruction_pointer = unsafe { interpreter.instruction_pointer.offset(offset + 2) }; // <- Safe4U (offset): If the computed offset is non-zero, `self` must be derived from a pointer to some allocated object. (+1 more No checks for this API in the raw result.)
  15 | }

// src/interpreter.rs
  23 | pub struct Interpreter {
  24 |     /// The current instruction pointer.
  25 |     pub instruction_pointer: *const u8,
  26 |     /// The gas state.
  27 |     pub gas: Gas,
  28 |     /// Contract information and invoking data
  29 |     pub contract: Contract,
  30 |     /// The execution control flag. If this is not set to `Continue`, the interpreter will stop
  31 |     /// execution.
  32 |     pub instruction_result: InstructionResult,
  33 |     /// Currently run Bytecode that instruction result will point to.
  34 |     /// Bytecode is owned by the contract.
  35 |     pub bytecode: Bytes,
  36 |     /// Whether we are Interpreting the Ethereum Object Format (EOF) bytecode.
  37 |     /// This is local field that is set from `contract.is_eof()`.
  38 |     pub is_eof: bool,
  39 |     /// Is init flag for eof create
  40 |     pub is_eof_init: bool,
  41 |     /// Shared memory.
  42 |     ///
  43 |     /// Note: This field is only set while running the interpreter loop.
  44 |     /// Otherwise it is taken and replaced with empty shared memory.
  45 |     pub shared_memory: SharedMemory,
  46 |     /// Stack.
  47 |     pub stack: Stack,
  48 |     /// EOF function stack.
  49 |     pub function_stack: FunctionStack,
  50 |     /// The return data buffer for internal calls.
  51 |     /// It has multi usage:
  52 |     ///
  53 |     /// * It contains the output bytes of call sub call.
  54 |     /// * When this interpreter finishes execution it contains the output bytes of this contract.
  55 |     pub return_data_buffer: Bytes,
  56 |     /// Whether the interpreter is in "staticcall" mode, meaning no state changes can happen.
  57 |     pub is_static: bool,
  58 |     /// Actions that the EVM should do.
  59 |     ///
  60 |     /// Set inside CALL or CREATE instructions and RETURN or REVERT instructions. Additionally those instructions will set
  61 |     /// InstructionResult to CallOrCreate/Return/Revert so we know the reason.
  62 |     pub next_action: InterpreterAction,
  63 | }
```

**Analysis.** `rjump` reads `offset` from the bytes at `interpreter.instruction_pointer`, then applies `offset + 2` to that pointer. EOF validation checks the encoded jump, but safe code can change the public `instruction_pointer` independently of `bytecode`. `require_eof!` checks only `is_eof`. The archived full run reported `violation` for the allocation-range rule at line 14. The generated testcase failed to compile, so the archive has no passing rerun. [Rule 414 result](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/revm-interpreter-10.0.3/src-instructions-control-rs-14-48/step2-core-rule-414/result.json#L30)

#### TP 46 — `rjumpi`

- **Crate** `revm-interpreter-10.0.3`
- **Safe4U ID** `revm-interpreter-10.0.3/src/instructions/control.rs/rjumpi/16`
- **RuKLEE** **Outside the 188-row match set, included among the additional 27 RuKLEE TP reports.** Safe4U lists 123.
- **Additional 27 check** **Included in RuKLEE’s additional 27 TP reports**, reference row 123. Row 123 archive context — Archived full matrix records `klee-error` at `src/instructions/control.rs:28`. [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/instructions/control.rs#L17)

```text
// src/instructions/control.rs
  17 | pub fn rjumpi<H: Host + ?Sized>(interpreter: &mut Interpreter, _host: &mut H) {
  18 |     require_eof!(interpreter);
  19 |     gas!(interpreter, gas::CONDITION_JUMP_GAS);
  20 |     pop!(interpreter, condition);
     | // ...
  23 |     let mut offset = 2;
  24 |     if !condition.is_zero() {
  25 |         offset += unsafe { read_i16(interpreter.instruction_pointer) } as isize;
  26 |     }
  28 |     interpreter.instruction_pointer = unsafe { interpreter.instruction_pointer.offset(offset) }; // <- Safe4U (offset): If the computed offset is non-zero, the entire memory range between `self` and the resulting pointer must lie within the bounds of that allocated object.
  29 | }

// src/interpreter.rs
  23 | pub struct Interpreter {
  24 |     /// The current instruction pointer.
  25 |     pub instruction_pointer: *const u8,
  26 |     /// The gas state.
  27 |     pub gas: Gas,
  28 |     /// Contract information and invoking data
  29 |     pub contract: Contract,
  30 |     /// The execution control flag. If this is not set to `Continue`, the interpreter will stop
  31 |     /// execution.
  32 |     pub instruction_result: InstructionResult,
  33 |     /// Currently run Bytecode that instruction result will point to.
  34 |     /// Bytecode is owned by the contract.
  35 |     pub bytecode: Bytes,
  36 |     /// Whether we are Interpreting the Ethereum Object Format (EOF) bytecode.
  37 |     /// This is local field that is set from `contract.is_eof()`.
  38 |     pub is_eof: bool,
  39 |     /// Is init flag for eof create
  40 |     pub is_eof_init: bool,
  41 |     /// Shared memory.
  42 |     ///
  43 |     /// Note: This field is only set while running the interpreter loop.
  44 |     /// Otherwise it is taken and replaced with empty shared memory.
  45 |     pub shared_memory: SharedMemory,
  46 |     /// Stack.
  47 |     pub stack: Stack,
  48 |     /// EOF function stack.
  49 |     pub function_stack: FunctionStack,
  50 |     /// The return data buffer for internal calls.
  51 |     /// It has multi usage:
  52 |     ///
  53 |     /// * It contains the output bytes of call sub call.
  54 |     /// * When this interpreter finishes execution it contains the output bytes of this contract.
  55 |     pub return_data_buffer: Bytes,
  56 |     /// Whether the interpreter is in "staticcall" mode, meaning no state changes can happen.
  57 |     pub is_static: bool,
  58 |     /// Actions that the EVM should do.
  59 |     ///
  60 |     /// Set inside CALL or CREATE instructions and RETURN or REVERT instructions. Additionally those instructions will set
  61 |     /// InstructionResult to CallOrCreate/Return/Revert so we know the reason.
  62 |     pub next_action: InterpreterAction,
  63 | }
```

**Analysis.** `offset` starts at `2` for fallthrough. If `condition` is nonzero, `rjumpi` adds the signed displacement read from `interpreter.instruction_pointer`. Both paths apply `offset` to that same public pointer at line 28 and rely on it still pointing to the immediate bytes in the validated bytecode. RuKLEE recorded `klee-error` (return code `-11`) for both rules at line 28. [Archived matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/revm-interpreter-10.0.3/full-matrix-results.json#L5299)

#### TP 47 — `rjumpv`

- **Crate** `revm-interpreter-10.0.3`
- **Safe4U ID** `revm-interpreter-10.0.3/src/instructions/control.rs/rjumpv/30`
- **RuKLEE** **Outside the 188-row match set, included among the additional 27 RuKLEE TP reports.** Safe4U lists 124.
- **Additional 27 check** **Included in RuKLEE’s additional 27 TP reports**, reference row 124. Row 124 archive context — Archived full matrix records `klee-error` at lines 45, 48, and 53. [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/instructions/control.rs#L31)

```text
// src/instructions/control.rs
  31 | pub fn rjumpv<H: Host + ?Sized>(interpreter: &mut Interpreter, _host: &mut H) {
  32 |     require_eof!(interpreter);
  33 |     gas!(interpreter, gas::CONDITION_JUMP_GAS);
  34 |     pop!(interpreter, case);
  35 |     let case = as_isize_saturated!(case);
  37 |     let max_index = unsafe { *interpreter.instruction_pointer } as isize;
     | // ...
  40 |     let mut offset = (max_index + 1) * 2 + 1;
  42 |     if case <= max_index {
  43 |         offset += unsafe {
  44 |             read_i16(
  45 |                 interpreter // <- Safe4U (offset): The computed byte offset `count * size_of::<T>()` must fit in `isize` without wrapping around. (+1 more No checks for this API in the raw result.)
  46 |                     .instruction_pointer
     | // ...
  48 |                     .offset(1 + case * 2),
  49 |             )
  50 |         } as isize;
  51 |     }
  53 |     interpreter.instruction_pointer = unsafe { interpreter.instruction_pointer.offset(offset) }; // <- Safe4U (offset): The computed byte offset `count * size_of::<T>()` must fit in `isize` without wrapping around. (+1 more No checks for this API in the raw result.)
  54 | }

// src/interpreter.rs
  23 | pub struct Interpreter {
  24 |     /// The current instruction pointer.
  25 |     pub instruction_pointer: *const u8,
  26 |     /// The gas state.
  27 |     pub gas: Gas,
  28 |     /// Contract information and invoking data
  29 |     pub contract: Contract,
  30 |     /// The execution control flag. If this is not set to `Continue`, the interpreter will stop
  31 |     /// execution.
  32 |     pub instruction_result: InstructionResult,
  33 |     /// Currently run Bytecode that instruction result will point to.
  34 |     /// Bytecode is owned by the contract.
  35 |     pub bytecode: Bytes,
  36 |     /// Whether we are Interpreting the Ethereum Object Format (EOF) bytecode.
  37 |     /// This is local field that is set from `contract.is_eof()`.
  38 |     pub is_eof: bool,
  39 |     /// Is init flag for eof create
  40 |     pub is_eof_init: bool,
  41 |     /// Shared memory.
  42 |     ///
  43 |     /// Note: This field is only set while running the interpreter loop.
  44 |     /// Otherwise it is taken and replaced with empty shared memory.
  45 |     pub shared_memory: SharedMemory,
  46 |     /// Stack.
  47 |     pub stack: Stack,
  48 |     /// EOF function stack.
  49 |     pub function_stack: FunctionStack,
  50 |     /// The return data buffer for internal calls.
  51 |     /// It has multi usage:
  52 |     ///
  53 |     /// * It contains the output bytes of call sub call.
  54 |     /// * When this interpreter finishes execution it contains the output bytes of this contract.
  55 |     pub return_data_buffer: Bytes,
  56 |     /// Whether the interpreter is in "staticcall" mode, meaning no state changes can happen.
  57 |     pub is_static: bool,
  58 |     /// Actions that the EVM should do.
  59 |     ///
  60 |     /// Set inside CALL or CREATE instructions and RETURN or REVERT instructions. Additionally those instructions will set
  61 |     /// InstructionResult to CallOrCreate/Return/Revert so we know the reason.
  62 |     pub next_action: InterpreterAction,
  63 | }
```

**Analysis.** `rjumpv` reads `max_index` from `interpreter.instruction_pointer`. `case <= max_index` selects an entry via `.offset(1 + case * 2)`, and the final `.offset(offset)` jumps or skips the table. The comparison bounds the entry index against the decoded header. Both pointer operations still rely on `instruction_pointer` pointing into the validated bytecode at the table header, and safe code can change that public field. RuKLEE recorded `klee-error` (return code `-11`) at the archived offset locations on lines 45, 48, and 53. [Archived matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/revm-interpreter-10.0.3/full-matrix-results.json#L5485)

#### TP 48 — `exchange`

- **Crate** `revm-interpreter-10.0.3`
- **Safe4U ID** `revm-interpreter-10.0.3/src/interpreter/stack.rs/exchange/268`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 133. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/interpreter/stack.rs#L269) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/revm-interpreter-10.0.3/full-matrix-results.json)

```text
// src/interpreter/stack.rs
  14 | pub struct Stack {
  15 |     /// The underlying data of the stack.
  16 |     data: Vec<U256>,
  17 | }

  39 | impl Stack {
     | // ...
 269 | pub fn exchange(&mut self, n: usize, m: usize) -> Result<(), InstructionResult> {
 270 |     assume!(m > 0, "overlapping exchange");
 271 |     let len = self.data.len();
 272 |     let n_m_index = n + m;
 273 |     if n_m_index >= len {
 274 |         return Err(InstructionResult::StackUnderflow);
 275 |     }
     | // ...
 277 |     unsafe {
     | // ...
 282 |         let top = self.data.as_mut_ptr().add(len - 1);
 283 |         core::ptr::swap_nonoverlapping(top.sub(n), top.sub(n_m_index), 1); // <- Safe4U (sub): If the computed offset is non-zero, the address computation must not wrap around the edge of the address space.
 284 |     }
 285 |     Ok(())
 286 | }
     | // ...
 366 | }
```

**Analysis.** The bounds check relies on `n <= n_m_index`, where `n_m_index = n + m`. With overflow checks disabled, the sum can wrap to a value below `len` while `n` is still outside the stack. The check then passes, and `top.sub(n)` can compute a pointer before the stack allocation. RuKLEE's symbolic rerun confirmed the allocation-range violation at `top.sub(n)`. Safe4U's alert names address-space wraparound, which is a separate condition from leaving the allocation. [`step2-core-rule-621` at `src/interpreter/stack.rs:283:44`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/revm-interpreter-10.0.3/src-interpreter-stack-rs-283-44/step2-core-rule-621/result.json)

### roqoqo-quest-0.14.4

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/roqoqo-quest-0.14.4/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/roqoqo-quest-0.14.4/run.log)

#### TP 49 — `set`

- **Crate** `roqoqo-quest-0.14.4`
- **Safe4U ID** `roqoqo-quest-0.14.4/src/quest_bindings.rs/set/258`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 144. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-API match in the additional 27 TP reports.** Related same-function reference row 143 reports core::raw pointer dereference. [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/roqoqo-quest-0.14.4/src/quest_bindings.rs#L259) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/roqoqo-quest-0.14.4/full-matrix-results.json)

```text
// src/quest_bindings.rs
 226 | pub struct ComplexMatrixN {
 227 |     /// Internally stored C ComplexMatrix.
 228 |     pub complex_matrix: quest_sys::ComplexMatrixN,
 229 |     /// The dimension of the complex matrix
 230 |     pub dimension: usize,
 231 | }

 233 | impl ComplexMatrixN {
     | // ...
 259 | pub fn set(&mut self, row: usize, column: usize, value: Complex64) -> Result<(), &'static str> {
 260 |     if row >= self.dimension || column >= self.dimension {
 261 |         return Err("Row or column index out of bounds");
 262 |     }
 263 |     let real = value.re;
 264 |     let imag = value.im;
 265 |     unsafe {
 266 |         let real_pointer = self.complex_matrix.real;
 267 |         let real_row_pointer = *real_pointer.add(row); // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing.
 268 |         *real_row_pointer.add(column) = real; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing.
 269 |         let imag_pointer = self.complex_matrix.imag;
 270 |         let imag_row_pointer = *imag_pointer.add(row); // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing.
 271 |         *imag_row_pointer.add(column) = imag; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing.
 272 |     }
 273 |     Ok(())
 274 | }
     | // ...
 275 | }
```

**Analysis.** The matrix dimensions must agree with the FFI row allocations. RuKLEE reproduced out-of-allocation pointer offsets. [`step2-core-rule-617` at `src/quest_bindings.rs:267:37` (representative of 4 records)](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/roqoqo-quest-0.14.4/src-quest_bindings-rs-267-37/step2-core-rule-617/result.json)

### rust-crypto-0.2.36

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/rust-crypto-0.2.36/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/rust-crypto-0.2.36/run.log)

#### TP 50 — `write_u64v_le`

- **Crate** `rust-crypto-0.2.36`
- **Safe4U ID** `rust-crypto-0.2.36/src/cryptoutil.rs/write_u64v_le/41`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 146, 147. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/rust-crypto-0.2.36/src/cryptoutil.rs#L42) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/full-matrix-results.json)

```text
// src/cryptoutil.rs
  42 | pub fn write_u64v_le(dst: &mut[u8], input: &[u64]) {
  43 |     assert!(dst.len() == 8 * input.len());
  44 |     unsafe {
  45 |         let mut x: *mut u8 = dst.get_unchecked_mut(0); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
  46 |         let mut y: *const u64 = input.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  47 |         for _ in 0..input.len() {
  48 |             let tmp = (*y).to_le();
  49 |             ptr::copy_nonoverlapping(&tmp as *const _ as *const u8, x, 8);
  50 |             x = x.offset(8);
  51 |             y = y.offset(1);
  52 |         }
  53 |     }
  54 | }
```

**Analysis.** In `write_u64v_le`, `assert!(dst.len() == 8 * input.len())` passes when both `dst` and `input` are empty. The function then calls `dst.get_unchecked_mut(0)` and `input.get_unchecked(0)` before the loop, so skipping the loop body still leaves both index-zero accesses out of bounds. RuKLEE's symbolic reruns confirmed both violations inside `write_u64v_le`. Reachability through the crate's exported API remains unverified. [`step2-supplement-7` at `src/cryptoutil.rs:45:30`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/src-cryptoutil-rs-45-30/step2-supplement-7/result.json) · [`step2-supplement-1` at `src/cryptoutil.rs:46:33`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/src-cryptoutil-rs-46-33/step2-supplement-1/result.json)

#### TP 51 — `write_u32v_le`

- **Crate** `rust-crypto-0.2.36`
- **Safe4U ID** `rust-crypto-0.2.36/src/cryptoutil.rs/write_u32v_le/78`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 148, 149. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/rust-crypto-0.2.36/src/cryptoutil.rs#L79) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/full-matrix-results.json)

```text
// src/cryptoutil.rs
  79 | pub fn write_u32v_le (dst: &mut[u8], input: &[u32]) {
  80 |     assert!(dst.len() == 4 * input.len());
  81 |     unsafe {
  82 |         let mut x: *mut u8 = dst.get_unchecked_mut(0); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
  83 |         let mut y: *const u32 = input.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  84 |         for _ in 0..input.len() {
  85 |             let tmp = (*y).to_le();
  86 |             ptr::copy_nonoverlapping(&tmp as *const _ as *const u8, x, 4);
  87 |             x = x.offset(4);
  88 |             y = y.offset(1);
  89 |         }
  90 |     }
  91 | }
```

**Analysis.** In `write_u32v_le`, `assert!(dst.len() == 4 * input.len())` passes when both `dst` and `input` are empty. The calls to `dst.get_unchecked_mut(0)` and `input.get_unchecked(0)` happen before the loop, so both indices are out of bounds even though the loop body would run zero times. RuKLEE's symbolic reruns confirmed both violations inside `write_u32v_le`. Reachability through the crate's exported API remains unverified. [`step2-supplement-7` at `src/cryptoutil.rs:82:30`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/src-cryptoutil-rs-82-30/step2-supplement-7/result.json) · [`step2-supplement-1` at `src/cryptoutil.rs:83:33`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/src-cryptoutil-rs-83-33/step2-supplement-1/result.json)

#### TP 52 — `read_u64v_be`

- **Crate** `rust-crypto-0.2.36`
- **Safe4U ID** `rust-crypto-0.2.36/src/cryptoutil.rs/read_u64v_be/93`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 150, 151. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/rust-crypto-0.2.36/src/cryptoutil.rs#L94) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/full-matrix-results.json)

```text
// src/cryptoutil.rs
  94 | pub fn read_u64v_be(dst: &mut[u64], input: &[u8]) {
  95 |     assert!(dst.len() * 8 == input.len());
  96 |     unsafe {
  97 |         let mut x: *mut u64 = dst.get_unchecked_mut(0); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
  98 |         let mut y: *const u8 = input.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  99 |         for _ in 0..dst.len() {
 100 |             let mut tmp: u64 = mem::uninitialized();
 101 |             ptr::copy_nonoverlapping(y, &mut tmp as *mut _ as *mut u8, 8);
 102 |             *x = u64::from_be(tmp);
 103 |             x = x.offset(1);
 104 |             y = y.offset(8);
 105 |         }
 106 |     }
 107 | }
```

**Analysis.** The length equality permits an empty destination before its unchecked access. RuKLEE reproduced the destination index failure. The source index remains a candidate. [`step2-supplement-7` at `src/cryptoutil.rs:97:31`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/src-cryptoutil-rs-97-31/step2-supplement-7/result.json)

#### TP 53 — `read_u64v_le`

- **Crate** `rust-crypto-0.2.36`
- **Safe4U ID** `rust-crypto-0.2.36/src/cryptoutil.rs/read_u64v_le/109`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 153, 154. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/rust-crypto-0.2.36/src/cryptoutil.rs#L110) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/full-matrix-results.json)

```text
// src/cryptoutil.rs
 110 | pub fn read_u64v_le(dst: &mut[u64], input: &[u8]) {
 111 |     assert!(dst.len() * 8 == input.len());
 112 |     unsafe {
 113 |         let mut x: *mut u64 = dst.get_unchecked_mut(0); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
 114 |         let mut y: *const u8 = input.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
 115 |         for _ in 0..dst.len() {
 116 |             let mut tmp: u64 = mem::uninitialized();
 117 |             ptr::copy_nonoverlapping(y, &mut tmp as *mut _ as *mut u8, 8);
 118 |             *x = u64::from_le(tmp);
 119 |             x = x.offset(1);
 120 |             y = y.offset(8);
 121 |         }
 122 |     }
 123 | }
```

**Analysis.** The length equality permits an empty destination before its unchecked access. RuKLEE reproduced the destination index failure. The source index remains a candidate. [`step2-supplement-7` at `src/cryptoutil.rs:113:31`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/src-cryptoutil-rs-113-31/step2-supplement-7/result.json)

#### TP 54 — `read_u32v_be`

- **Crate** `rust-crypto-0.2.36`
- **Safe4U ID** `rust-crypto-0.2.36/src/cryptoutil.rs/read_u32v_be/125`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 156, 157. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/rust-crypto-0.2.36/src/cryptoutil.rs#L126) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/full-matrix-results.json)

```text
// src/cryptoutil.rs
 126 | pub fn read_u32v_be(dst: &mut[u32], input: &[u8]) {
 127 |     assert!(dst.len() * 4 == input.len());
 128 |     unsafe {
 129 |         let mut x: *mut u32 = dst.get_unchecked_mut(0); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
 130 |         let mut y: *const u8 = input.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
 131 |         for _ in 0..dst.len() {
 132 |             let mut tmp: u32 = mem::uninitialized();
 133 |             ptr::copy_nonoverlapping(y, &mut tmp as *mut _ as *mut u8, 4);
 134 |             *x = u32::from_be(tmp);
 135 |             x = x.offset(1);
 136 |             y = y.offset(4);
 137 |         }
 138 |     }
 139 | }
```

**Analysis.** The length equality permits an empty destination before its unchecked access. RuKLEE reproduced the destination index failure. The source index remains a candidate. [`step2-supplement-7` at `src/cryptoutil.rs:129:31`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/src-cryptoutil-rs-129-31/step2-supplement-7/result.json)

#### TP 55 — `read_u32v_le`

- **Crate** `rust-crypto-0.2.36`
- **Safe4U ID** `rust-crypto-0.2.36/src/cryptoutil.rs/read_u32v_le/141`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 159, 160. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/rust-crypto-0.2.36/src/cryptoutil.rs#L142) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/full-matrix-results.json)

```text
// src/cryptoutil.rs
 142 | pub fn read_u32v_le(dst: &mut[u32], input: &[u8]) {
 143 |     assert!(dst.len() * 4 == input.len());
 144 |     unsafe {
 145 |         let mut x: *mut u32 = dst.get_unchecked_mut(0); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
 146 |         let mut y: *const u8 = input.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
 147 |         for _ in 0..dst.len() {
 148 |             let mut tmp: u32 = mem::uninitialized();
 149 |             ptr::copy_nonoverlapping(y, &mut tmp as *mut _ as *mut u8, 4);
 150 |             *x = u32::from_le(tmp);
 151 |             x = x.offset(1);
 152 |             y = y.offset(4);
 153 |         }
 154 |     }
 155 | }
```

**Analysis.** The length equality permits an empty destination before its unchecked access. RuKLEE reproduced the destination index failure. The source index remains a candidate. [`step2-supplement-7` at `src/cryptoutil.rs:145:31`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/src-cryptoutil-rs-145-31/step2-supplement-7/result.json)

#### TP 56 — `fixed_time_eq`

- **Crate** `rust-crypto-0.2.36`
- **Safe4U ID** `rust-crypto-0.2.36/src/util.rs/fixed_time_eq/42`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 165. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/rust-crypto-0.2.36/src/util.rs#L43) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/rust-crypto-0.2.36/full-matrix-results.json)

```text
// src/util.rs
  43 | pub fn fixed_time_eq(lhs: &[u8], rhs: &[u8]) -> bool {
  44 |     if lhs.len() != rhs.len() {
  45 |         false
  46 |     } else {
  47 |         let count = lhs.len() as libc::size_t;
  49 |         unsafe {
  50 |             let lhsp = lhs.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  51 |             let rhsp = rhs.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  52 |             rust_crypto_util_fixed_time_eq_asm(lhsp, rhsp, count) == 0
  53 |         }
  54 |     }
  55 | }
```

**Analysis.** The public safe function permits equally sized empty slices, then uses get_unchecked(0) before calling the comparison routine.

### shaman-0.1.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/shaman-0.1.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/shaman-0.1.0/run.log)

#### TP 57 — `write_u64v_le`

- **Crate** `shaman-0.1.0`
- **Safe4U ID** `shaman-0.1.0/src/cryptoutil.rs/write_u64v_le/41`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 166, 167. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/shaman-0.1.0/src/cryptoutil.rs#L42) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/shaman-0.1.0/full-matrix-results.json)

```text
// src/cryptoutil.rs
  42 | pub fn write_u64v_le(dst: &mut[u8], input: &[u64]) {
  43 |     assert!(dst.len() == 8 * input.len());
  44 |     unsafe {
  45 |         let mut x: *mut u8 = dst.get_unchecked_mut(0); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
  46 |         let mut y: *const u64 = input.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  47 |         for _ in (0..input.len()) {
  48 |             let tmp = (*y).to_le();
  49 |             ptr::copy_nonoverlapping(&tmp as *const _ as *const u8, x, 8);
  50 |             x = x.offset(8);
  51 |             y = y.offset(1);
  52 |         }
  53 |     }
  54 | }
```

**Analysis.** The public safe length check permits both slices to be empty, while the function indexes element zero before the loop.

#### TP 58 — `write_u32v_le`

- **Crate** `shaman-0.1.0`
- **Safe4U ID** `shaman-0.1.0/src/cryptoutil.rs/write_u32v_le/78`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 168, 169. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/shaman-0.1.0/src/cryptoutil.rs#L79) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/shaman-0.1.0/full-matrix-results.json)

```text
// src/cryptoutil.rs
  79 | pub fn write_u32v_le (dst: &mut[u8], input: &[u32]) {
  80 |     assert!(dst.len() == 4 * input.len());
  81 |     unsafe {
  82 |         let mut x: *mut u8 = dst.get_unchecked_mut(0); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
  83 |         let mut y: *const u32 = input.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  84 |         for _ in 0..input.len() {
  85 |             let tmp = (*y).to_le();
  86 |             ptr::copy_nonoverlapping(&tmp as *const _ as *const u8, x, 4);
  87 |             x = x.offset(4);
  88 |             y = y.offset(1);
  89 |         }
  90 |     }
  91 | }
```

**Analysis.** The public safe length check permits both slices to be empty, while the function indexes element zero before the loop.

#### TP 59 — `read_u64v_be`

- **Crate** `shaman-0.1.0`
- **Safe4U ID** `shaman-0.1.0/src/cryptoutil.rs/read_u64v_be/93`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 170, 171. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/shaman-0.1.0/src/cryptoutil.rs#L94) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/shaman-0.1.0/full-matrix-results.json)

```text
// src/cryptoutil.rs
  94 | pub fn read_u64v_be(dst: &mut[u64], input: &[u8]) {
  95 |     assert!(dst.len() * 8 == input.len());
  96 |     unsafe {
  97 |         let mut x: *mut u64 = dst.get_unchecked_mut(0); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
  98 |         let mut y: *const u8 = input.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  99 |         for _ in (0..dst.len()) {
 100 |             let mut tmp: u64 = mem::uninitialized();
 101 |             ptr::copy_nonoverlapping(y, &mut tmp as *mut _ as *mut u8, 8);
 102 |             *x = u64::from_be(tmp);
 103 |             x = x.offset(1);
 104 |             y = y.offset(8);
 105 |         }
 106 |     }
 107 | }
```

**Analysis.** The public safe length check permits both slices to be empty, while the function indexes element zero before the loop.

#### TP 60 — `read_u64v_le`

- **Crate** `shaman-0.1.0`
- **Safe4U ID** `shaman-0.1.0/src/cryptoutil.rs/read_u64v_le/109`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 173, 174. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/shaman-0.1.0/src/cryptoutil.rs#L110) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/shaman-0.1.0/full-matrix-results.json)

```text
// src/cryptoutil.rs
 110 | pub fn read_u64v_le(dst: &mut[u64], input: &[u8]) {
 111 |     assert!(dst.len() * 8 == input.len());
 112 |     unsafe {
 113 |         let mut x: *mut u64 = dst.get_unchecked_mut(0); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
 114 |         let mut y: *const u8 = input.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
 115 |         for _ in (0..dst.len()) {
 116 |             let mut tmp: u64 = mem::uninitialized();
 117 |             ptr::copy_nonoverlapping(y, &mut tmp as *mut _ as *mut u8, 8);
 118 |             *x = u64::from_le(tmp);
 119 |             x = x.offset(1);
 120 |             y = y.offset(8);
 121 |         }
 122 |     }
 123 | }
```

**Analysis.** The public safe length check permits both slices to be empty, while the function indexes element zero before the loop.

#### TP 61 — `read_u32v_be`

- **Crate** `shaman-0.1.0`
- **Safe4U ID** `shaman-0.1.0/src/cryptoutil.rs/read_u32v_be/125`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 176, 177. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/shaman-0.1.0/src/cryptoutil.rs#L126) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/shaman-0.1.0/full-matrix-results.json)

```text
// src/cryptoutil.rs
 126 | pub fn read_u32v_be(dst: &mut[u32], input: &[u8]) {
 127 |     assert!(dst.len() * 4 == input.len());
 128 |     unsafe {
 129 |         let mut x: *mut u32 = dst.get_unchecked_mut(0); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
 130 |         let mut y: *const u8 = input.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
 131 |         for _ in (0..dst.len()) {
 132 |             let mut tmp: u32 = mem::uninitialized();
 133 |             ptr::copy_nonoverlapping(y, &mut tmp as *mut _ as *mut u8, 4);
 134 |             *x = u32::from_be(tmp);
 135 |             x = x.offset(1);
 136 |             y = y.offset(4);
 137 |         }
 138 |     }
 139 | }
```

**Analysis.** The public safe length check permits both slices to be empty, while the function indexes element zero before the loop.

#### TP 62 — `read_u32v_le`

- **Crate** `shaman-0.1.0`
- **Safe4U ID** `shaman-0.1.0/src/cryptoutil.rs/read_u32v_le/141`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) rows 179, 180. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/shaman-0.1.0/src/cryptoutil.rs#L142) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/shaman-0.1.0/full-matrix-results.json)

```text
// src/cryptoutil.rs
 142 | pub fn read_u32v_le(dst: &mut[u32], input: &[u8]) {
 143 |     assert!(dst.len() * 4 == input.len());
 144 |     unsafe {
 145 |         let mut x: *mut u32 = dst.get_unchecked_mut(0); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
 146 |         let mut y: *const u8 = input.get_unchecked(0); // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
 147 |         for _ in (0..dst.len()) {
 148 |             let mut tmp: u32 = mem::uninitialized();
 149 |             ptr::copy_nonoverlapping(y, &mut tmp as *mut _ as *mut u8, 4);
 150 |             *x = u32::from_le(tmp);
 151 |             x = x.offset(1);
 152 |             y = y.offset(4);
 153 |         }
 154 |     }
 155 | }
```

**Analysis.** The public safe length check permits both slices to be empty, while the function indexes element zero before the loop.

### splay_tree-0.3.1

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/splay_tree-0.3.1/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/splay_tree-0.3.1/run.log)

#### TP 63 — `node_ref`

- **Crate** `splay_tree-0.3.1`
- **Safe4U ID** `splay_tree-0.3.1/src/tree_core.rs/node_ref/420`
- **RuKLEE** **Reported and reproduced in the archived full run.** Reference row 185 is outside the 188 local matches. [Local comparison row](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md?plain=1#L266)
- **Additional 27 check** **Included in RuKLEE’s additional 27 TP reports**, reference row 185. Row 185 archive context — Caller spelling discrepancy. The archived violation at `src/tree_core.rs:422` uses `Tree::<K, V>::node_ref`. The reason for exclusion from the 188 local matches has not been established. [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/splay_tree-0.3.1/src/tree_core.rs#L421) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/splay_tree-0.3.1/full-matrix-results.json)

```text
// src/tree_core.rs
  12 | pub type NodeIndex = u32;

  60 | pub struct Tree<K, V> {
  61 |     root: NodeIndex,
  62 |     nodes: Vec<Node<K, V>>,
  63 | }

 405 | impl<K, V> Tree<K, V> {
     | // ...
 421 | pub fn node_ref(&self, i: NodeIndex) -> &Node<K, V> {
 422 |     unsafe { self.nodes.get_unchecked(i as usize) } // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
 423 | }
     | // ...
 455 | }
```

**Analysis.** `NodeIndex` is a `u32` alias. `node_ref(i)` passes `i` directly to `self.nodes.get_unchecked`, which requires `(i as usize) < self.nodes.len()`. RuKLEE recorded and reproduced a violation of that bound at line 422. The archive names the caller `tree_core::Tree::<K, V>::node_ref`, while reference row 185 uses `tree_core::Tree::node_ref`. The reason this row is outside the 188 local matches remains unverified. [`step2-supplement-1` at `src/tree_core.rs:422:18`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/splay_tree-0.3.1/src-tree_core-rs-422-18/step2-supplement-1/result.json)

#### TP 64 — `node_mut`

- **Crate** `splay_tree-0.3.1`
- **Safe4U ID** `splay_tree-0.3.1/src/tree_core.rs/node_mut/423`
- **RuKLEE** **Reported and reproduced in the archived full run.** Reference row 184 is outside the 188 local matches. [Local comparison row](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md?plain=1#L265)
- **Additional 27 check** **Included in RuKLEE’s additional 27 TP reports**, reference row 184. Row 184 archive context — Caller spelling discrepancy. The archived violation at `src/tree_core.rs:425` uses `Tree::<K, V>::node_mut`. The reason for exclusion from the 188 local matches has not been established. [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/splay_tree-0.3.1/src/tree_core.rs#L424) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/splay_tree-0.3.1/full-matrix-results.json)

```text
// src/tree_core.rs
  12 | pub type NodeIndex = u32;

  60 | pub struct Tree<K, V> {
  61 |     root: NodeIndex,
  62 |     nodes: Vec<Node<K, V>>,
  63 | }
  64 | impl<K, V> Tree<K, V>
  65 | where
  66 |     K: Ord,
  67 | {
  68 |     pub fn new() -> Self {
  69 |         Tree {
  70 |             root: 0,
  71 |             nodes: Vec::new(),
  72 |         }
  73 |     }
     |     // ...
     | }

 405 | impl<K, V> Tree<K, V> {
     | // ...
 424 | pub fn node_mut(&mut self, i: NodeIndex) -> &mut Node<K, V> {
 425 |     unsafe { self.nodes.get_unchecked_mut(i as usize) } // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
 426 | }
     | // ...
 455 | }
```

**Analysis.** `NodeIndex` is an alias for `u32` and has no constructor that checks bounds. `Tree::new()` leaves `nodes` empty, and `node_mut(i)` uses its argument directly without checking `i < self.nodes.len()`. RuKLEE reproduced the bounds violation at line 425. The archive names the caller `tree_core::Tree::<K, V>::node_mut`, while reference row 184 uses `tree_core::Tree::node_mut`. The reason this row is outside the 188 local matches remains unverified. [`step2-supplement-7` at `src/tree_core.rs:425:18`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/splay_tree-0.3.1/src-tree_core-rs-425-18/step2-supplement-7/result.json)

### stackvector-1.1.1

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/stackvector-1.1.1/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/stackvector-1.1.1/run.log)

#### TP 65 — `insert_from_slice`

- **Crate** `stackvector-1.1.1`
- **Safe4U ID** `stackvector-1.1.1/src/lib.rs/insert_from_slice/746`
- **RuKLEE** **Yes in the local RuKLEE match table**, shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row 191. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/stackvector-1.1.1/src/lib.rs#L747) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/stackvector-1.1.1/full-matrix-results.json)

```text
// src/lib.rs
 321 | pub struct StackVec<A: Array> {
     | // ...
 325 |     pub data: mem::MaybeUninit<A>,
 326 |     pub length: usize,
 327 | }

 329 | impl<A: Array> StackVec<A> {
     |     // ...
 442 |     pub fn len(&self) -> usize {
 443 |         self.length
 444 |     }
     |     // ...
 454 |     pub fn capacity(&self) -> usize {
 455 |         A::size()
 456 |     }
     |     // ...
 721 | }

 723 | impl<A: Array> StackVec<A>
 724 | where
 725 |     A::Item: Copy, {
     | // ...
 747 | pub fn insert_from_slice(&mut self, index: usize, slice: &[A::Item]) {
 748 |     assert!(index <= self.len() && self.len() + slice.len() <= self.capacity());
 749 |     unsafe {
 750 |         let len = self.len();
 751 |         let slice_ptr = slice.as_ptr();
 752 |         let ptr = self.as_mut_ptr().padd(index);
 753 |         ptr::copy(ptr, ptr.padd(slice.len()), len - index);
 754 |         ptr::copy_nonoverlapping(slice_ptr, ptr, slice.len()); // <- Safe4U (copy_nonoverlapping): The memory region beginning at `src` with size `count * size_of::<T>()` bytes must not overlap the memory region beginning at `dst` with the same size.
 755 |         self.set_len(len + slice.len());
 756 |     }
 757 | }
     | // ...
 767 | }

 822 | impl<A: Array> ops::DerefMut for StackVec<A> {
 823 |     #[inline]
 824 |     fn deref_mut(&mut self) -> &mut [A::Item] {
 825 |         unsafe {
 826 |             let ptr = self.data.as_mut_ptr() as *mut A::Item;
 827 |             slice::from_raw_parts_mut(ptr, self.len())
 828 |         }
 829 |     }
 830 | }
```

`self.as_mut_ptr()` at line 752 resolves to the slice method through `StackVec::deref_mut`. [Rust slice documentation](https://doc.rust-lang.org/std/primitive.slice.html#method.as_mut_ptr)

```rust
// core::slice
impl<T> [T] {
    pub const fn as_mut_ptr(&mut self) -> *mut T {
        self as *mut [T] as *mut T
    }
}
```

**Analysis.** This counts as a **TP under the function-and-callsite rule**. Safe4U identified `insert_from_slice` and `copy_nonoverlapping` at line 754. Its overlap explanation is **incorrect** under valid Rust borrowing because the shared source `slice` cannot alias the destination storage borrowed through `&mut self`.

`StackVec` has no `as_mut_ptr` method of its own. At line 752, the compiler inserts `DerefMut::deref_mut(self)` to obtain the mutable slice that receives the `as_mut_ptr()` call. The receiver adjustment is equivalent to the following. [Rust method lookup](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)

```rust
let items: &mut [A::Item] = std::ops::DerefMut::deref_mut(self);
let ptr = items.as_mut_ptr().padd(index);
```

`deref_mut` creates `items` with `self.len()` elements. With an accurate `len()` and no integer overflow, the assertion proves that `index + slice.len()` fits in the backing array. The copy can still extend beyond `items` into spare capacity, where write access through the slice-derived `ptr` is not guaranteed. RuKLEE reproduced a destination-writability violation in its model. This explanation does not require changing the public `length` field. [Rust pointer provenance](https://doc.rust-lang.org/std/ptr/index.html#provenance) · [RuKLEE writability result](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/stackvector-1.1.1/src-lib-rs-754-13/step2-core-rule-489/result.json) · [Unconfirmed overlap candidate](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/stackvector-1.1.1/src-lib-rs-754-13/step2-core-rule-492/result.json)

## FP region (Shihao)

### arrow2-0.18.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/arrow2-0.18.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/arrow2-0.18.0/run.log) · [Rerun log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/arrow2-0.18.0/rerun.log)

#### FP 1 — `start_end`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/offset.rs/start_end/156`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.** The published RuKLEE table names the underlying unchecked call in row 20.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/offset.rs#L157)

```text
// src/offset.rs
  13 | pub struct Offsets<O: Offset>(Vec<O>);

  59 | impl<O: Offset> Offsets<O> {
     | // ...
  68 | pub fn new_zeroed(length: usize) -> Self {
  69 |     Self(vec![O::zero(); length + 1])
  70 | }
     | // ...
 304 | }

  59 | impl<O: Offset> Offsets<O> {
     | // ...
 176 | pub fn len_proxy(&self) -> usize {
 177 |     self.0.len() - 1
 178 | }
     | // ...
 304 | }

  59 | impl<O: Offset> Offsets<O> {
     | // ...
 167 | pub unsafe fn start_end_unchecked(&self, index: usize) -> (usize, usize) {
     | // ...
 169 |     let start = self.0.get_unchecked(index).to_usize();
 170 |     let end = self.0.get_unchecked(index + 1).to_usize();
 171 |     (start, end)
 172 | }
     | // ...
 304 | }

  59 | impl<O: Offset> Offsets<O> {
     | // ...
 157 | pub fn start_end(&self, index: usize) -> (usize, usize) {
     | // ...
 159 |     assert!(index < self.len_proxy());
 160 |     unsafe { self.start_end_unchecked(index) } // <- Safe4U (start_end_unchecked): `index` must be less than `self.len()`.
 161 | }
     | // ...
 304 | }
```

**Rechecked verdict.** **TP with integer overflow checks disabled.** The FP heading records Shihao’s verdict. This alert shares the constructor root cause of TP 1.

For a nonempty backing vector of length n, len_proxy() returns n - 1. The guard index < n - 1 ensures both index and index + 1 are in bounds. This proves the relationship that Safe4U’s explanation failed to establish for valid states.

With overflow checks disabled, the safe constructor new_zeroed(usize::MAX) evaluates length + 1 as zero at line 69 and creates an empty vector without a large allocation. At line 177, len_proxy() evaluates 0 - 1 as usize::MAX. start_end(0) therefore passes line 159 and reaches get_unchecked(0) on the empty vector at line 169, violating its precondition.

```rust
use arrow2::offset::Offsets;

fn main() {
    let offsets = Offsets::<i32>::new_zeroed(usize::MAX);
    let _ = offsets.start_end(0);
}
```

This source-derived reproducer requires overflow-checks=false, the usual release setting. With overflow checks enabled, construction panics at length + 1. This recheck examined source and archived evidence without executing the reproducer.

**RuKLEE evidence.** The local comparison table includes the underlying get_unchecked operations in row 20. The archived full matrix contains two matching entries at src/offset.rs:160, both using step2-supplement-1 with status low-confidence-sat. Neither records a passing full rerun. The archive supports a candidate detection at this site. The arithmetic above establishes the safe constructor-to-accessor path. [Archived matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/arrow2-0.18.0/full-matrix-results.json)

#### FP 2 — `slice`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/array/null.rs/slice/60`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/null.rs#L61)

```text
// src/array/null.rs
  15 | pub struct NullArray {
  16 |     data_type: DataType,
  17 |     length: usize,
  18 | }

  57 | impl NullArray {
     | // ...
  61 | pub fn slice(&mut self, offset: usize, length: usize) {
  62 |     assert!(
  63 |         offset + length <= self.len(),
  64 |         "the offset of the new array cannot exceed the arrays' length"
  65 |     );
  66 |     unsafe { self.slice_unchecked(offset, length) }; // <- Safe4U (slice_unchecked): `offset + length` must be less than `self.len()`.
  67 | }
  68 |
  69 | /// Returns a slice of the [`NullArray`].
  70 | /// # Safety
  71 | /// The caller must ensure that `offset + length < self.len()`.
  72 | pub unsafe fn slice_unchecked(&mut self, _offset: usize, length: usize) {
  73 |     self.length = length;
  74 | }
  75 |
  76 | #[inline]
  77 | fn len(&self) -> usize {
  78 |     self.length
  79 | }
  80 | }
```

**Analysis.** **Reviewed verdict — FP.** `NullArray` stores only a data type and a logical length. `slice_unchecked` ignores offset and assigns `self.length = length`. Equality at the old end permits whole-array and empty-end slices and preserves these fields’ invariants. The strict inequality in the comment `offset + length < self.len()` is excessive. No memory is read or written through a backing value buffer at this operation.

#### FP 3 — `get`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/array/boolean/mod.rs/get/151`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/boolean/mod.rs#L152)

```text
// src/array/boolean/mod.rs
  51 | pub struct BooleanArray {
  52 |     data_type: DataType,
  53 |     values: Bitmap,
  54 |     validity: Option<Bitmap>,
  55 | }

  57 | impl BooleanArray {
     | // ...
 140 | /// Returns the element at index `i` as bool
 141 | /// # Safety
 142 | /// Caller must be sure that `i < self.len()`
 143 | #[inline]
 144 | pub unsafe fn value_unchecked(&self, i: usize) -> bool {
 145 |     self.values.get_bit_unchecked(i)
 146 | }
     | // ...
 152 | pub fn get(&self, i: usize) -> Option<bool> {
 153 |     if !self.is_null(i) {
     | // ...
 155 |         unsafe { Some(self.value_unchecked(i)) } // <- Safe4U (value_unchecked): `i` must be less than `self.len()`.
 156 |     } else {
 157 |         None
 158 |     }
 159 | }
     | // ...
 374 | }

// src/array/mod.rs
  32 | pub trait Array: Send + Sync + dyn_clone::DynClone + 'static {
     | // ...
  75 | fn is_null(&self, i: usize) -> bool {
  76 |     assert!(i < self.len());
  77 |     unsafe { self.is_null_unchecked(i) }
  78 | }
     | // ...
 145 | }
```

**Analysis.** `Array::is_null` asserts `i < self.len()` before `get` can call `value_unchecked(i)`. For `BooleanArray`, the trait's `len()` delegates to `BooleanArray::len()`, which returns the same bitmap length required by `self.values.get_bit_unchecked(i)`.

**Supporting code.** [BooleanArray length](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/boolean/mod.rs#L109) · [Trait implementation macro](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/mod.rs#L628) · [Bitmap lookup](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/bitmap/immutable.rs#L227) · [Byte lookup](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/bitmap/utils/mod.rs#L77)

```text
// src/array/boolean/mod.rs
  57 | impl BooleanArray {
     |     // ...
 109 |     pub fn len(&self) -> usize {
 110 |         self.values.len()
 111 |     }
     |     // ...
 374 | }

 376 | impl Array for BooleanArray {
 377 |     impl_common_array!();
     |     // ...
 387 | }

// src/array/mod.rs
 628 | macro_rules! impl_common_array {
 629 |     () => {
     |         // ...
 641 |         fn len(&self) -> usize {
 642 |             self.len()
 643 |         }
     |         // ...
 664 |     };
 665 | }

// src/bitmap/immutable.rs
  46 | pub struct Bitmap {
  47 |     bytes: Arc<Bytes<u8>>,
     |     // ...
  49 |     offset: usize,
  50 |     length: usize,
     |     // ...
  53 | }

  79 | impl Bitmap {
     |     // ...
 103 |     pub fn len(&self) -> usize {
 104 |         self.length
 105 |     }
     |     // ...
 227 |     pub unsafe fn get_bit_unchecked(&self, i: usize) -> bool {
 228 |         get_bit_unchecked(&self.bytes, self.offset + i)
 229 |     }
     |     // ...
 374 | }

// src/bitmap/utils/mod.rs
  19 | const BIT_MASK: [u8; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
     | // ...
  77 | pub unsafe fn get_bit_unchecked(data: &[u8], i: usize) -> bool {
  78 |     (*data.as_ptr().add(i >> 3) & BIT_MASK[i & 7]) != 0
  79 | }
```

#### FP 4 — `get`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/array/binary/mod.rs/get/160`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/binary/mod.rs#L161)

```text
// src/array/binary/mod.rs
  61 | pub struct BinaryArray<O: Offset> {
  62 |     data_type: DataType,
  63 |     offsets: OffsetsBuffer<O>,
  64 |     values: Buffer<u8>,
  65 |     validity: Option<Bitmap>,
  66 | }

  68 | impl<O: Offset> BinaryArray<O> {
     | // ...
 161 | pub fn get(&self, i: usize) -> Option<&[u8]> {
 162 |     if !self.is_null(i) {
     | // ...
 164 |         unsafe { Some(self.value_unchecked(i)) } // <- Safe4U (value_unchecked): `i` must be less than `self.len`.
 165 |     } else {
 166 |         None
 167 |     }
 168 | }
     | // ...
 402 | }

// src/array/mod.rs
  32 | pub trait Array: Send + Sync + dyn_clone::DynClone + 'static {
     | // ...
  75 | fn is_null(&self, i: usize) -> bool {
  76 |     assert!(i < self.len());
  77 |     unsafe { self.is_null_unchecked(i) }
  78 | }
     | // ...
 145 | }
```

**Analysis.** The shared Array::is_null implementation asserts i < self.len() before any call to value_unchecked.

#### FP 5 — `get`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/array/utf8/mod.rs/get/179`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/utf8/mod.rs#L180)

```text
// src/array/utf8/mod.rs
  72 | pub struct Utf8Array<O: Offset> {
  73 |     data_type: DataType,
  74 |     offsets: OffsetsBuffer<O>,
  75 |     values: Buffer<u8>,
  76 |     validity: Option<Bitmap>,
  77 | }

  80 | impl<O: Offset> Utf8Array<O> {
     | // ...
 180 | pub fn get(&self, i: usize) -> Option<&str> {
 181 |     if !self.is_null(i) {
     | // ...
 183 |         unsafe { Some(self.value_unchecked(i)) } // <- Safe4U (value_unchecked): `i` must be less than `self.len`.
 184 |     } else {
 185 |         None
 186 |     }
 187 | }
     | // ...
 516 | }

// src/array/mod.rs
  32 | pub trait Array: Send + Sync + dyn_clone::DynClone + 'static {
     | // ...
  75 | fn is_null(&self, i: usize) -> bool {
  76 |     assert!(i < self.len());
  77 |     unsafe { self.is_null_unchecked(i) }
  78 | }
     | // ...
 145 | }
```

**Analysis.** The shared Array::is_null implementation asserts i < self.len() before any call to value_unchecked.

#### FP 6 — `get`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/array/fixed_size_binary/mod.rs/get/165`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/fixed_size_binary/mod.rs#L166)

```text
// src/array/fixed_size_binary/mod.rs
  16 | pub struct FixedSizeBinaryArray {
  17 |     size: usize, // this is redundant with `data_type`, but useful to not have to deconstruct the data_type.
  18 |     data_type: DataType,
  19 |     values: Buffer<u8>,
  20 |     validity: Option<Bitmap>,
  21 | }

 125 | impl FixedSizeBinaryArray {
     | // ...
 166 | pub fn get(&self, i: usize) -> Option<&[u8]> {
 167 |     if !self.is_null(i) {
     | // ...
 169 |         unsafe { Some(self.value_unchecked(i)) } // <- Safe4U (value_unchecked): `i` must be less than `self.len`.
 170 |     } else {
 171 |         None
 172 |     }
 173 | }
     | // ...
 202 | }

// src/array/mod.rs
  32 | pub trait Array: Send + Sync + dyn_clone::DynClone + 'static {
     | // ...
  75 | fn is_null(&self, i: usize) -> bool {
  76 |     assert!(i < self.len());
  77 |     unsafe { self.is_null_unchecked(i) }
  78 | }
     | // ...
 145 | }
```

**Analysis.** The shared Array::is_null implementation asserts i < self.len() before any call to value_unchecked.

#### FP 7 — `build_extend_null_bits`

- **Crate** `arrow2-0.18.0`
- **Reviewed verdict** **TP** for the documented callsite precondition.
- **Safe4U ID** `arrow2-0.18.0/src/array/growable/utils.rs/build_extend_null_bits/6`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/growable/utils.rs#L5) · [Array trait](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/mod.rs#L32)

```text
// src/array/mod.rs
  32 | pub trait Array: Send + Sync + dyn_clone::DynClone + 'static {
     |     // ...
  41 |     fn len(&self) -> usize;
     |     // ...
  52 |     /// The validity of the [`Array`]: every array has an optional [`Bitmap`] that, when available
  53 |     /// specifies whether the array slot is valid or not (null).
  54 |     /// When the validity is [`None`], all slots are valid.
  55 |     fn validity(&self) -> Option<&Bitmap>;
     |     // ...
 145 | }

// src/bitmap/immutable.rs
  45 | #[derive(Clone)]
  46 | pub struct Bitmap {
  47 |     bytes: Arc<Bytes<u8>>,
  48 |     // both are measured in bits. They are used to bound the bitmap to a region of Bytes.
  49 |     offset: usize,
  50 |     length: usize,
     |     // ...
  52 |     unset_bits: usize,
  53 | }

  79 | impl Bitmap {
     |     // ...
 103 |     pub fn len(&self) -> usize {
 104 |         self.length
 105 |     }
     |     // ...
 133 |     pub fn as_slice(&self) -> (&[u8], usize, usize) {
 134 |         let start = self.offset / 8;
 135 |         let len = (self.offset % 8 + self.length).saturating_add(7) / 8;
 136 |         (
 137 |             &self.bytes[start..start + len],
 138 |             self.offset % 8,
 139 |             self.length,
 140 |         )
 141 |     }
     |     // ...
 374 | }

// src/array/growable/utils.rs
   1 | use crate::{array::Array, bitmap::MutableBitmap, offset::Offset};
     | // ...
   5 | pub(super) type ExtendNullBits<'a> = Box<dyn Fn(&mut MutableBitmap, usize, usize) + 'a>;

   7 | pub(super) fn build_extend_null_bits(array: &dyn Array, use_validity: bool) -> ExtendNullBits {
   8 |     if let Some(bitmap) = array.validity() {
   9 |         Box::new(move |validity, start, len| {
  10 |             debug_assert!(start + len <= bitmap.len());
  11 |             let (slice, offset, _) = bitmap.as_slice();
     | // ...
  13 |             unsafe {
  14 |                 validity.extend_from_slice_unchecked(slice, start + offset, len); // <- Safe4U (extend_from_slice_unchecked): `offset + length` must be less than or equal to `slice.len() * 8`.
  15 |             }
  16 |         })
  17 |     } else if use_validity {
  18 |         Box::new(|validity, _, len| {
  19 |             validity.extend_constant(len, true);
  20 |         })
  21 |     } else {
  22 |         Box::new(|_, _, _| {})
  23 |     }
  24 | }

// src/bitmap/mutable.rs
 511 | impl MutableBitmap {
     |     // ...
 688 |     /// # Safety
 689 |     /// Caller must ensure `offset + length <= slice.len() * 8`
 690 |     #[inline]
 691 |     pub unsafe fn extend_from_slice_unchecked(
 692 |         &mut self,
 693 |         slice: &[u8],
 694 |         offset: usize,
 695 |         length: usize,
 696 |     ) {
 697 |         if length == 0 {
 698 |             return;
 699 |         };
 700 |         let is_aligned = self.length % 8 == 0;
 701 |         let other_is_aligned = offset % 8 == 0;
 702 |         match (is_aligned, other_is_aligned) {
 703 |             (true, true) => self.extend_aligned(slice, offset, length),
 704 |             (false, true) => self.extend_unaligned(slice, offset, length),
     |             // ...
 706 |             _ => self.extend_from_trusted_len_iter(BitmapIter::new(slice, offset, length)),
 707 |         }
     |         // ...
 709 |         debug_assert_eq!(self.length.saturating_add(7) / 8, self.buffer.len());
 710 |     }
     |     // ...
 741 | }
```

**Validity bitmap.** Each bit records whether an array slot contains a value. A true bit means a present value and a false bit means null. For example, [Some(10), None, Some(30)] has validity bits [true, false, true]. array.validity() returns the source bitmap, and None means every slot is valid. The closure argument validity is the destination MutableBitmap. It appends the selected source bits to that destination. The bitmap offset from as_slice() is measured in bits and accounts for a source bitmap that already represents a slice.

**Analysis.** **TP for the documented callsite precondition.** With debug assertions disabled, the safe closure can pass a range whose end exceeds the source bytes. At line 14 the bound is `start + offset + len <= slice.len() * 8`. For a valid bitmap range, `start + len <= bitmap.len()` and `as_slice()` provides room for `offset + bitmap.len()` bits. The closure only enforces the first bound with `debug_assert!`. A later bounds check in the callee can stop the read after the precondition has already been violated. [Bitmap slice bounds](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/bitmap/immutable.rs#L133)

#### FP 8 — `slice`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/array/map/mod.rs/slice/114`
- **Reviewed verdict** **TP** at the flagged callsite when overflow checks are disabled.
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/map/mod.rs#L115)

```text
// src/array/map/mod.rs
  19 | pub struct MapArray {
  20 |     data_type: DataType,
     | // ...
  22 |     offsets: OffsetsBuffer<i32>,
  23 |     field: Box<dyn Array>,
     | // ...
  25 |     validity: Option<Bitmap>,
  26 | }

 111 | impl MapArray {
     | // ...
 115 |     pub fn slice(&mut self, offset: usize, length: usize) {
 116 |         assert!(
 117 |             offset + length <= self.len(),
 118 |             "the offset of the new Buffer cannot exceed the existing length"
 119 |         );
 120 |         unsafe { self.slice_unchecked(offset, length) } // <- Safe4U (slice_unchecked): The caller must ensure that `offset + length < self.len()`.
 121 |     }
 122 | 
 123 |     /// Returns a slice of this [`MapArray`].
 124 |     /// # Safety
 125 |     /// The caller must ensure that `offset + length < self.len()`.
 126 |     #[inline]
 127 |     pub unsafe fn slice_unchecked(&mut self, offset: usize, length: usize) {
 128 |         self.validity.as_mut().and_then(|bitmap| {
 129 |             bitmap.slice_unchecked(offset, length);
 130 |             (bitmap.unset_bits() > 0).then(|| bitmap)
 131 |         });
 132 |         self.offsets.slice_unchecked(offset, length + 1);
 133 |     }
     | // ...
 152 | }
```

**Analysis.** **Boqin’s verdict — TP when overflow checks are disabled.** Ending a slice exactly at `self.len()` is valid because the offsets buffer includes the final end offset. The reviewed finding concerns integer overflow in the same bounds check. With overflow checks disabled, `offset + length` can wrap to a small value that passes `assert!`. The wrapper then passes the original `offset` and `length` to `slice_unchecked`. If a validity bitmap is present, its unchecked slice receives those same arguments even though the requested range exceeds the bitmap. [Offsets buffer length and slicing](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/offset.rs#L382)

#### FP 9 — `get`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/array/primitive/mod.rs/get/204`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/primitive/mod.rs#L205)

```text
// src/array/primitive/mod.rs
  52 | pub struct PrimitiveArray<T: NativeType> {
  53 |     data_type: DataType,
  54 |     values: Buffer<T>,
  55 |     validity: Option<Bitmap>,
  56 | }

  77 | impl<T: NativeType> PrimitiveArray<T> {
     | // ...
 205 | pub fn get(&self, i: usize) -> Option<T> {
 206 |     if !self.is_null(i) {
     | // ...
 208 |         unsafe { Some(self.value_unchecked(i)) } // <- Safe4U (value_unchecked): The index `i` must be less than `self.len()`.
 209 |     } else {
 210 |         None
 211 |     }
 212 | }
     | // ...
 433 | }

// src/array/mod.rs
  32 | pub trait Array: Send + Sync + dyn_clone::DynClone + 'static {
     | // ...
  75 | fn is_null(&self, i: usize) -> bool {
  76 |     assert!(i < self.len());
  77 |     unsafe { self.is_null_unchecked(i) }
  78 | }
     | // ...
 145 | }
```

**Analysis.** The shared Array::is_null implementation asserts i < self.len() before any call to value_unchecked.

#### FP 10 — `slice`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/array/list/mod.rs/slice/113`
- **Reviewed verdict** **TP** at the flagged callsite when overflow checks are disabled.
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/list/mod.rs#L114)

```text
// src/array/list/mod.rs
  21 | pub struct ListArray<O: Offset> {
  22 |     data_type: DataType,
  23 |     offsets: OffsetsBuffer<O>,
  24 |     values: Box<dyn Array>,
  25 |     validity: Option<Bitmap>,
  26 | }

 110 | impl<O: Offset> ListArray<O> {
     | // ...
 114 |     pub fn slice(&mut self, offset: usize, length: usize) {
 115 |         assert!(
 116 |             offset + length <= self.len(),
 117 |             "the offset of the new Buffer cannot exceed the existing length"
 118 |         );
 119 |         unsafe { self.slice_unchecked(offset, length) } // <- Safe4U (slice_unchecked): The caller must ensure that `offset + length < self.len()`.
 120 |     }
     |     // ...
 125 |     pub unsafe fn slice_unchecked(&mut self, offset: usize, length: usize) {
 126 |         self.validity.as_mut().and_then(|bitmap| {
 127 |             bitmap.slice_unchecked(offset, length);
 128 |             (bitmap.unset_bits() > 0).then(|| bitmap)
 129 |         });
 130 |         self.offsets.slice_unchecked(offset, length + 1);
 131 |     }
     | // ...
 136 | }
```

**Analysis.** **Boqin’s verdict — TP when overflow checks are disabled.** A slice may end exactly at `self.len()` because the offsets buffer includes one extra entry. With overflow checks disabled, `offset + length` can wrap and pass `assert!`. The wrapper forwards the original `offset` and `length` to `slice_unchecked`. If a validity bitmap is present, its unchecked slice receives the out-of-bounds range.

#### FP 11 — `get`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/array/fixed_size_list/mod.rs/get/175`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/fixed_size_list/mod.rs#L176)

```text
// src/array/fixed_size_list/mod.rs
  21 | pub struct FixedSizeListArray {
  22 |     size: usize, // this is redundant with `data_type`, but useful to not have to deconstruct the data_type.
  23 |     data_type: DataType,
  24 |     values: Box<dyn Array>,
  25 |     validity: Option<Bitmap>,
  26 | }

 138 | impl FixedSizeListArray {
     | // ...
 176 | pub fn get(&self, i: usize) -> Option<Box<dyn Array>> {
 177 |     if !self.is_null(i) {
     | // ...
 179 |         unsafe { Some(self.value_unchecked(i)) } // <- Safe4U (value_unchecked): `i` must be less than `self.len()`.
 180 |     } else {
 181 |         None
 182 |     }
 183 | }
     | // ...
 184 | }

// src/array/mod.rs
  32 | pub trait Array: Send + Sync + dyn_clone::DynClone + 'static {
     | // ...
  75 | fn is_null(&self, i: usize) -> bool {
  76 |     assert!(i < self.len());
  77 |     unsafe { self.is_null_unchecked(i) }
  78 | }
     | // ...
 145 | }
```

**Analysis.** The shared Array::is_null implementation asserts i < self.len() before any call to value_unchecked.

#### FP 12 — `key_value`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/array/dictionary/mod.rs/key_value/368`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/dictionary/mod.rs#L369)

```text
// src/array/dictionary/mod.rs
 109 | pub struct DictionaryArray<K: DictionaryKey> {
 110 |     data_type: DataType,
 111 |     keys: PrimitiveArray<K>,
 112 |     values: Box<dyn Array>,
 113 | }

 139 | impl<K: DictionaryKey> DictionaryArray<K> {
     | // ...
 149 | pub fn try_new(
 150 |     data_type: DataType,
 151 |     keys: PrimitiveArray<K>,
 152 |     values: Box<dyn Array>,
 153 | ) -> Result<Self, Error> {
 154 |     check_data_type(K::KEY_TYPE, &data_type, values.data_type())?;
 156 |     if keys.null_count() != keys.len() {
 157 |         if K::always_fits_usize() {
     | // ...
 160 |             unsafe { check_indexes_unchecked(keys.values(), values.len()) }?;
 161 |         } else {
 162 |             check_indexes(keys.values(), values.len())?;
 163 |         }
 164 |     }
 166 |     Ok(Self {
 167 |         data_type,
 168 |         keys,
 169 |         values,
 170 |     })
 171 | }
     | // ...
 403 | }

  38 | pub unsafe trait DictionaryKey: NativeType + TryInto<usize> + TryFrom<usize> + Hash {
  39 | /// The corresponding [`IntegerType`] of this key
  40 | const KEY_TYPE: IntegerType;
  41 |
  42 | /// Represents this key as a `usize`.
  43 | /// # Safety
  44 | /// The caller _must_ have checked that the value can be casted to `usize`.
  45 |
  46 | unsafe fn as_usize(self) -> usize {
  47 |     match self.try_into() {
  48 |         Ok(v) => v,
  49 |         Err(_) => unreachable_unchecked(),
  50 |     }
  51 | }
     | // ...
  57 | }

 139 | impl<K: DictionaryKey> DictionaryArray<K> {
     | // ...
 369 | pub fn key_value(&self, index: usize) -> usize {
 370 |     // safety - invariant of the struct
 371 |     unsafe { self.keys.values()[index].as_usize() } // <- Safe4U (as_usize): The caller must have checked that the key value can be cast to `usize` without loss or invalid conversion.
 372 | }
     | // ...
 403 | }
```

**Analysis.** **Reviewed verdict — TP.** The safety comment for `as_usize` requires the caller to ensure the stored key converts to `usize`. `i32` implements `DictionaryKey`, and a negative `i32` fails that conversion. `try_new` skips key validation when all slots are null. `key_value` still reads the stored key at an in-bounds index and calls `as_usize`, where a failed conversion reaches `unreachable_unchecked()`. [Signed key implementation](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/dictionary/mod.rs#L65)

#### FP 13 — `value`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/array/dictionary/mod.rs/value/386`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/dictionary/mod.rs#L387)

```text
// src/array/dictionary/mod.rs
 109 | pub struct DictionaryArray<K: DictionaryKey> {
 110 |     data_type: DataType,
 111 |     keys: PrimitiveArray<K>,
 112 |     values: Box<dyn Array>,
 113 | }

 139 | impl<K: DictionaryKey> DictionaryArray<K> {
     | // ...
 149 | pub fn try_new(
 150 |     data_type: DataType,
 151 |     keys: PrimitiveArray<K>,
 152 |     values: Box<dyn Array>,
 153 | ) -> Result<Self, Error> {
 154 |     check_data_type(K::KEY_TYPE, &data_type, values.data_type())?;
 156 |     if keys.null_count() != keys.len() {
 157 |         if K::always_fits_usize() {
     | // ...
 160 |             unsafe { check_indexes_unchecked(keys.values(), values.len()) }?;
 161 |         } else {
 162 |             check_indexes(keys.values(), values.len())?;
 163 |         }
 164 |     }
 166 |     Ok(Self {
 167 |         data_type,
 168 |         keys,
 169 |         values,
 170 |     })
 171 | }
     | // ...
 403 | }

  38 | pub unsafe trait DictionaryKey: NativeType + TryInto<usize> + TryFrom<usize> + Hash {
     | // ...
  46 | unsafe fn as_usize(self) -> usize {
  47 |     match self.try_into() {
  48 |         Ok(v) => v,
  49 |         Err(_) => unreachable_unchecked(),
  50 |     }
  51 | }
     | // ...
  57 | }

 139 | impl<K: DictionaryKey> DictionaryArray<K> {
     | // ...
 387 | pub fn value(&self, index: usize) -> Box<dyn Scalar> {
     | // ...
 389 |     let index = unsafe { self.keys.value(index).as_usize() }; // <- Safe4U (as_usize): The caller must have checked that the key value can be cast to `usize` without loss or invalid conversion.
 390 |     new_scalar(self.values.as_ref(), index)
 391 | }
     | // ...
 403 | }
```

**Analysis.** **Reviewed verdict — TP.** The safety comment for `as_usize` requires the caller to ensure the stored key converts to `usize`. `try_new` skips this validation when all key slots are null, and `self.keys.value(index)` reads the stored key even at a null slot. A negative `i32` key at an in-bounds index fails the conversion and reaches `unreachable_unchecked()` inside `as_usize`. [Signed key implementation](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/dictionary/mod.rs#L65) · [Primitive key accessor](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/primitive/mod.rs#L188)

#### FP 14 — `try_push_valid`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/array/dictionary/value_map.rs/try_push_valid/133`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/dictionary/value_map.rs#L134)

```text
// src/array/dictionary/value_map.rs
  63 | pub struct ValueMap<K: DictionaryKey, M: MutableArray> {
  64 |     pub values: M,
  65 |     pub map: HashMap<Hashed<K>, (), BuildHasherDefault<PassthroughHasher>>, // NB: *only* use insert_hashed_nocheck() and no other hashmap API
  66 | }

  68 | impl<K: DictionaryKey, M: MutableArray> ValueMap<K, M> {
     | // ...
 134 | pub fn try_push_valid<V>(
 135 |     &mut self,
 136 |     value: V,
 137 |     mut push: impl FnMut(&mut M, V) -> Result<()>,
 138 | ) -> Result<K>
 139 | where
 140 |     M: Indexable,
 141 |     V: AsIndexed<M>,
 142 |     M::Type: Eq + Hash,
 143 | {
 144 |     let hash = ahash_hash(value.as_indexed());
 145 |     Ok(
 146 |         match self.map.raw_entry_mut().from_hash(hash, |item| {
     | // ...
 148 |             let index = unsafe { item.key.as_usize() };
     | // ...
 150 |             let stored_value = unsafe { self.values.value_unchecked_at(index) }; // <- Safe4U (value_unchecked_at): The provided index `i` must be less than `self.len`.
 151 |             stored_value.borrow() == value.as_indexed()
 152 |         }) {
 153 |             RawEntryMut::Occupied(entry) => entry.key().key,
 154 |             RawEntryMut::Vacant(entry) => {
 155 |                 let index = self.values.len();
 156 |                 let key = K::try_from(index).map_err(|_| Error::Overflow)?;
 157 |                 entry.insert_hashed_nocheck(hash, Hashed { hash, key }, ()); // NB: don't use .insert() here!
 158 |                 push(&mut self.values, value)?;
 159 |                 debug_assert_eq!(self.values.len(), index + 1);
 160 |                 key
 161 |             }
 162 |         },
 163 |     )
 164 | }
     | // ...
 169 | }
```

**Analysis.** **Reviewed verdict — TP.** ValueMap inserts the new hash/key at index self.values.len() before the fallible push, and leaves it installed when push returns Err. Public MutableDictionaryArray::try_push/try_extend propagate Err and preserve the object for reuse. On a later insertion of the same value/hash, raw_entry_mut evaluates value_unchecked_at using that stale index, which equals the value array length when the failed append added no element. Indexable and TryPush are safe implementable traits, so a valid empty array implementation may return Err without appending and implement value_unchecked_at for its documented in-range inputs. The second safe insertion then calls that implementation out of range. Built-in MutableUtf8ValuesArray can also fail its offset conversion after appending bytes without adding the required offset. This is an error-recovery invariant defect, beyond a comment discrepancy.

**Evidence status.** Executed reproducer confirmed (no RuKLEE rerun for this path). A safe-Rust `MutableDictionaryArray<i32, FailingArray>` test (with `FailingArray: MutableArray + Indexable + TryPush<Option<i32>>` returning `Err(Error::Overflow)` without appending) returned `Err(Overflow)` on the first `try_push(Some(42))` and panicked on the second `try_push(Some(42))` via `ValueMap::try_push_valid` (`value_map.rs:150`) calling `value_unchecked_at(0)` on an empty array (`index out of bounds: the len is 0 but the index is 0`) in both `cargo run` and `cargo miri run`.

**Supporting source.** [src/array/dictionary/mutable.rs line 228](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/dictionary/mutable.rs#L228) · [src/array/utf8/mutable_values.rs line 395](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/array/utf8/mutable_values.rs#L395)

```text
// src/array/dictionary/mutable.rs
 228 |     M: MutableArray + Indexable + TryPush<Option<T>>,
 229 |     T: AsIndexed<M>,
 230 |     M::Type: Eq + Hash,
 231 | {
 232 |     fn try_push(&mut self, item: Option<T>) -> Result<()> {
 233 |         if let Some(value) = item {
 234 |             let key = self
 235 |                 .map
 236 |                 .try_push_valid(value, |arr, v| arr.try_push(Some(v)))?;
 237 |             self.keys.try_push(Some(key))?;
 238 |         } else {
 239 |             self.push_null();
 240 |         }

// src/array/utf8/mutable_values.rs
 395 | }
 396 | 
 397 | impl<O: Offset, T: AsRef<str>> TryPush<T> for MutableUtf8ValuesArray<O> {
 398 |     #[inline]
 399 |     fn try_push(&mut self, value: T) -> Result<()> {
 400 |         let bytes = value.as_ref().as_bytes();
 401 |         self.values.extend_from_slice(bytes);
 402 |         self.offsets.try_push_usize(bytes.len())
 403 |     }
```

#### FP 15 — `sliced`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/bitmap/immutable.rs/sliced/199`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/bitmap/immutable.rs#L200)

```text
// src/bitmap/immutable.rs
  46 | pub struct Bitmap {
  47 |     bytes: Arc<Bytes<u8>>,
     | // ...
  49 |     offset: usize,
  50 |     length: usize,
     | // ...
  52 |     unset_bits: usize,
  53 | }

  79 | impl Bitmap {
     | // ...
 200 | pub fn sliced(self, offset: usize, length: usize) -> Self {
 201 |     assert!(offset + length <= self.length);
 202 |     unsafe { self.sliced_unchecked(offset, length) } // <- Safe4U (sliced_unchecked): `self.offset + offset + length <= self.len()` must hold.
 203 | }
     | // ...
 374 | }
```

**Analysis.** **Boqin’s verdict — TP when overflow checks are disabled.** Ending the slice exactly at the bitmap length is valid. The reviewed finding concerns integer overflow in the slice bounds check.


#### FP 16 — `get_mut_slice`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/buffer/immutable.rs/get_mut_slice/230`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/buffer/immutable.rs#L231)

```text
// src/buffer/immutable.rs
  38 | pub struct Buffer<T> {
  39 |     /// the internal byte buffer.
  40 |     data: Arc<Bytes<T>>,
  42 |     /// The offset into the buffer.
  43 |     offset: usize,
     | // ...
  47 |     length: usize,
  48 | }

  70 | impl<T> Buffer<T> {
     | // ...
 231 | pub fn get_mut_slice(&mut self) -> Option<&mut [T]> {
 232 |     Arc::get_mut(&mut self.data)
 233 |         .and_then(|b| b.get_vec())
     | // ...
 235 |         .map(|x| unsafe { x.get_unchecked_mut(self.offset..self.offset + self.length) }) // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
 236 | }
     | // ...
 271 | }
```

**Analysis.** **Reviewed verdict — TP.** Arc::get_mut only supplies exclusivity. Buffer::slice and Buffer::sliced use an unchecked offset + length sum and slice_unchecked stores the new offset/length directly. In a release build, Buffer::from(vec![1u8]).sliced(usize::MAX, 1) passes the wrapped end check and stores offset=usize::MAX,length=1. The uniquely owned buffer then reaches get_unchecked_mut(usize::MAX..0) in get_mut_slice, violating the range precondition and forming an invalid slice. This safe API chain breaks the buffer invariant. With overflow checks enabled the earlier addition panics.

**Evidence status.** Executed reproducer confirmed (no RuKLEE rerun for this path). Running `Buffer::from(vec![1u8]).sliced(usize::MAX, 1)` then `get_mut_slice()` under `cargo run --release` wrapped `offset + length` (`offset=18446744073709551615, len=1`) and returned `Some(1)`; under `cargo miri run --release`, Miri aborted with `Undefined Behavior: arithmetic overflow in unchecked_sub` at `src/buffer/immutable.rs:235:31`.

**Supporting source.** [src/buffer/immutable.rs line 134](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/buffer/immutable.rs#L134) · [src/buffer/immutable.rs line 171](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/buffer/immutable.rs#L171)

```text
// src/buffer/immutable.rs
 134 |     pub fn sliced(self, offset: usize, length: usize) -> Self {
 135 |         assert!(
 136 |             offset + length <= self.len(),
 137 |             "the offset of the new Buffer cannot exceed the existing length"
 138 |         );
 139 |         // Safety: we just checked bounds
 140 |         unsafe { self.sliced_unchecked(offset, length) }
 141 |     }

// src/buffer/immutable.rs
 171 |     pub unsafe fn slice_unchecked(&mut self, offset: usize, length: usize) {
 172 |         self.offset += offset;
 173 |         self.length = length;
 174 |     }
```

#### FP 17 — `format`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/ffi/schema.rs/format/147`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/ffi/schema.rs#L148)

```text
// src/ffi/schema.rs
  59 | impl ArrowSchema {
     | // ...
 148 | pub(crate) fn format(&self) -> &str {
 149 |     assert!(!self.format.is_null());
     | // ...
 151 |     unsafe { CStr::from_ptr(self.format) } // <- Safe4U (from_ptr): readable range, NUL termination, single allocation, isize::MAX bound (4 No checks).
 152 |         .to_str()
 153 |         .expect("The external API has a non-utf8 as format")
 154 | }
     | // ...
 182 | }

// src/ffi/generated.rs
   6 | pub struct ArrowSchema {
   7 |     pub(super) format: *const ::std::os::raw::c_char,
   8 |     pub(super) name: *const ::std::os::raw::c_char,
   9 |     pub(super) metadata: *const ::std::os::raw::c_char,
  10 |     pub(super) flags: i64,
  11 |     pub(super) n_children: i64,
  12 |     pub(super) children: *mut *mut ArrowSchema,
  13 |     pub(super) dictionary: *mut ArrowSchema,
  14 |     pub(super) release: ::std::option::Option<unsafe extern "C" fn(arg1: *mut ArrowSchema)>,
  15 |     pub(super) private_data: *mut ::std::os::raw::c_void,
  16 | }
```

**Analysis.** **Reviewed verdict — FP.** ArrowSchema fields in ffi/generated.rs have pub(super) visibility. Safe export constructs format from an owned CString held in SchemaPrivateData, preserving allocation lifetime and NUL termination. ArrowSchema::empty supplies null and format asserts before reading it. Importing a foreign schema uses unsafe import_field_from_c with the C-data validity contract. A fabricated nonterminated pointer therefore requires an upstream unsafe-contract violation. The safe construction/import boundaries inspected here do not expose the claimed invalid read.

**Supporting source.** [src/ffi/generated.rs line 6](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/ffi/generated.rs#L6) · [src/ffi/mod.rs line 27](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/ffi/mod.rs#L27)

#### FP 18 — `name`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/ffi/schema.rs/name/158`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/ffi/schema.rs#L159)

```text
// src/ffi/schema.rs
  59 | impl ArrowSchema {
     | // ...
 159 | pub(crate) fn name(&self) -> &str {
 160 |     if self.name.is_null() {
 161 |         return "";
 162 |     }
     | // ...
 164 |     unsafe { CStr::from_ptr(self.name) }.to_str().unwrap() // <- Safe4U (from_ptr): readable range, NUL termination, single allocation, isize::MAX bound (4 No checks).
 165 | }
     | // ...
 182 | }

// src/ffi/generated.rs
   6 | pub struct ArrowSchema {
   7 |     pub(super) format: *const ::std::os::raw::c_char,
   8 |     pub(super) name: *const ::std::os::raw::c_char,
   9 |     pub(super) metadata: *const ::std::os::raw::c_char,
  10 |     pub(super) flags: i64,
  11 |     pub(super) n_children: i64,
  12 |     pub(super) children: *mut *mut ArrowSchema,
  13 |     pub(super) dictionary: *mut ArrowSchema,
  14 |     pub(super) release: ::std::option::Option<unsafe extern "C" fn(arg1: *mut ArrowSchema)>,
  15 |     pub(super) private_data: *mut ::std::os::raw::c_void,
  16 | }
```

**Analysis.** **Reviewed verdict — FP.** The name pointer follows the same private SchemaPrivateData/CString ownership as format. Empty schemas have a null name, handled before CStr::from_ptr. A non-null name from safe export remains NUL-terminated and owned for the schema lifetime. Foreign input enters through unsafe import_field_from_c. The reported missing local termination check does not give a safe caller an invalid name pointer.

**Supporting source.** [src/ffi/schema.rs line 105](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/ffi/schema.rs#L105)

#### FP 19 — `child`

- **Crate** `arrow2-0.18.0`
- **Safe4U ID** `arrow2-0.18.0/src/ffi/schema.rs/child/166`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/ffi/schema.rs#L167)

```text
// src/ffi/schema.rs
  59 | impl ArrowSchema {
     | // ...
 167 | pub(crate) fn child(&self, index: usize) -> &'static Self {
 168 |     assert!(index < self.n_children as usize);
 169 |     unsafe { self.children.add(index).as_ref().unwrap().as_ref().unwrap() } // <- Safe4U (add): The byte offset `count * size_of::<T>()`, computed without wrapping around, must fit in an `isize`. (+3 more No checks for this API in the raw result.)
 170 | }
     | // ...
 182 | }

// src/ffi/generated.rs
   6 | pub struct ArrowSchema {
   7 |     pub(super) format: *const ::std::os::raw::c_char,
   8 |     pub(super) name: *const ::std::os::raw::c_char,
   9 |     pub(super) metadata: *const ::std::os::raw::c_char,
  10 |     pub(super) flags: i64,
  11 |     pub(super) n_children: i64,
  12 |     pub(super) children: *mut *mut ArrowSchema,
  13 |     pub(super) dictionary: *mut ArrowSchema,
  14 |     pub(super) release: ::std::option::Option<unsafe extern "C" fn(arg1: *mut ArrowSchema)>,
  15 |     pub(super) private_data: *mut ::std::os::raw::c_void,
  16 | }
```

**Analysis.** **Reviewed verdict — FP.** Safe ArrowSchema::new obtains n_children from children_ptr.len() and keeps that vector alive in SchemaPrivateData. child asserts index < n_children before children.add(index). Fields are pub(super), and foreign schemas enter through the unsafe C-data import contract. Thus safe construction ties the count and pointer to the same allocation. Empty schemas reject every index. The arbitrary symbolic pointer/count combination does not establish the claimed safe-path pointer arithmetic failure.

**Supporting source.** [src/ffi/schema.rs line 65](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/arrow2-0.18.0/src/ffi/schema.rs#L65)

### azul-css-0.0.8

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/azul-css-0.0.8/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/azul-css-0.0.8/run.log)

#### FP 20 — `into_library_owned_string`

- **Crate** `azul-css-0.0.8`
- **Safe4U ID** `azul-css-0.0.8/src/corety.rs/into_library_owned_string/285`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/azul-css-0.0.8/src/corety.rs#L286)

```text
// src/corety.rs
 177 | pub struct AzString {
 178 |     pub vec: U8Vec,
 179 | }

 491 | impl_vec!(u8, U8Vec, U8VecDestructor, U8VecDestructorType, U8VecSlice, OptionU8);

 220 | impl AzString {
     | // ...
 286 | pub fn into_library_owned_string(self) -> String {
 287 |     match self.vec.destructor {
 288 |         U8VecDestructor::NoDestructor | U8VecDestructor::External(_) | U8VecDestructor::AlreadyDestroyed => {
 289 |             self.as_str().to_string()
 290 |         }
 291 |         U8VecDestructor::DefaultRust => {
 292 |             let m = core::mem::ManuallyDrop::new(self);
 293 |             unsafe { String::from_raw_parts(m.vec.ptr as *mut u8, m.vec.len, m.vec.cap) } // <- Safe4U (from_raw_parts): `length` must be less than or equal to `capacity`.
 294 |         }
 295 |     }
 296 | }
     | // ...
 434 | }

// src/macros.rs
  74 | #[repr(C)]
  75 | pub struct $struct_name {
  76 |     ptr: *const $struct_type,
  77 |     len: usize,
  78 |     cap: usize,
  79 |     destructor: $destructor_name,
  80 | }
```

**Analysis.** **Reviewed verdict — FP.** U8Vec fields ptr, len, cap and destructor are private macro-generated fields. from_vec records a Vec’s pointer, length and capacity together and forgets the original owner. The DefaultRust path transfers these values through ManuallyDrop. The reserve path validates Layout, changes ptr/cap only after successful allocation and panics on failure. Static/external/destructed variants use a copy branch instead of this String ownership transfer. The reviewed metadata flow preserves len <= cap for the flagged obligation. UTF-8 validity is a separate obligation from this alert’s length/capacity question.

**Supporting source.** [src/macros.rs line 119](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/azul-css-0.0.8/src/macros.rs#L119)

### falcon_capstone-0.5.2

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/falcon_capstone-0.5.2/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/falcon_capstone-0.5.2/run.log)

#### FP 21 — `reg_name`

- **Crate** `falcon_capstone-0.5.2`
- **Safe4U ID** `falcon_capstone-0.5.2/src/capstone.rs/reg_name/559`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/falcon_capstone-0.5.2/src/capstone.rs#L560)

```text
// src/capstone.rs
 433 | pub struct Capstone {
 434 |     handle: Cell<csh>,
 435 |     details_on: Cell<bool>,
 436 |     arch: cs_arch,
 437 | }

 453 | impl Capstone {
     | // ...
 560 | pub fn reg_name(&self, reg_id: u32) -> Option<&str> {
 561 |     let name = unsafe {
 562 |         let name = cs_reg_name(self.handle.get(), reg_id);
 563 |         if name.is_null() {
 564 |             return None;
 565 |         }
 566 |         CStr::from_ptr(name) // <- Safe4U (from_ptr): readable range, lifetime immutability, isize::MAX bound (3 No checks).
 567 |     };
 569 |     match name.to_str() {
 570 |         Ok(s) => Some(s),
 571 |         Err(_) => None,
 572 |     }
 573 | }
     | // ...
 602 | }
```

**Analysis.** **Reviewed verdict — FP.** Capstone::reg_name calls cs_reg_name with the privately held cs_open handle, checks null, and borrows the resulting C string. The Capstone 4 header documents a register-name string or NULL for an invalid register ID. Register names are library-owned strings. The safe Rust caller controls the register ID, while the foreign API supplies the string validity/lifetime. An unconstrained FFI return value in a model loses that contract. The reviewed path establishes no actual invalid C-string read.

**Supporting source.** [Capstone 4 register-name contract](https://github.com/capstone-engine/capstone/blob/4.0.2/include/capstone/capstone.h)

### hftbacktest-0.4.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/hftbacktest-0.4.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/hftbacktest-0.4.0/run.log)

#### FP 22 — `goto`

- **Crate** `hftbacktest-0.4.0`
- **Safe4U ID** `hftbacktest-0.4.0/src/backtest/mod.rs/goto/1136`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/hftbacktest-0.4.0/src/backtest/mod.rs#L1137)

```text
// src/backtest/mod.rs
1076 | pub struct MultiAssetSingleExchangeBacktest<MD, Local, Exchange> {
1077 |     cur_ts: i64,
1078 |     evs: EventSet,
1079 |     local: Vec<Local>,
1080 |     exch: Vec<Exchange>,
1081 |     _md_marker: PhantomData<MD>,
1082 | }

1084 | impl<MD, Local, Exchange> MultiAssetSingleExchangeBacktest<MD, Local, Exchange>
1085 | where
1086 |     MD: MarketDepth,
1087 |     Local: LocalProcessor<MD>,
1088 |     Exchange: Processor, {
     | // ...
1137 | pub fn goto<const WAIT_NEXT_FEED: bool>(
1138 |     &mut self,
1139 |     timestamp: i64,
1140 |     wait_order_response: WaitOrderResponse,
1141 | ) -> Result<bool, BacktestError> {
1142 |     let mut timestamp = timestamp;
1143 |     for (asset_no, local) in self.local.iter().enumerate() {
1144 |         self.evs
1145 |             .update_exch_order(asset_no, local.earliest_send_order_timestamp());
1146 |         self.evs
1147 |             .update_local_order(asset_no, local.earliest_recv_order_timestamp());
     | // ...
1154 |                     return Ok(true);
1155 |                 }
1156 |                 match ev.kind {
1157 |                     EventIntentKind::LocalData => {
1158 |                         let local = unsafe { self.local.get_unchecked_mut(ev.asset_no) }; // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
1159 |                         match local.process_data() {
1160 |                             Ok((next_ts, _)) => {
1161 |                                 self.evs.update_local_data(ev.asset_no, next_ts);
1162 |                             }
     | // ...
1171 |                             timestamp = ev.timestamp;
1172 |                         }
1173 |                     }
1174 |                     EventIntentKind::LocalOrder => {
1175 |                         let local = unsafe { self.local.get_unchecked_mut(ev.asset_no) }; // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
1176 |                         let wait_order_resp_id = match wait_order_response {
1177 |                             WaitOrderResponse::Specified {
1178 |                                 asset_no: wait_order_asset_no,
1179 |                                 order_id: wait_order_id,
     | // ...
1190 |                             local.earliest_recv_order_timestamp(),
1191 |                         );
1192 |                     }
1193 |                     EventIntentKind::ExchData => {
1194 |                         let exch = unsafe { self.exch.get_unchecked_mut(ev.asset_no) }; // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
1195 |                         match exch.process_data() {
1196 |                             Ok((next_ts, _)) => {
1197 |                                 self.evs.update_exch_data(ev.asset_no, next_ts);
1198 |                             }
     | // ...
1208 |                             exch.earliest_send_order_timestamp(),
1209 |                         );
1210 |                     }
1211 |                     EventIntentKind::ExchOrder => {
1212 |                         let exch = unsafe { self.exch.get_unchecked_mut(ev.asset_no) }; // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
1213 |                         let _ = exch.process_recv_order(ev.timestamp, None)?;
1214 |                         self.evs.update_exch_order(
1215 |                             ev.asset_no,
1216 |                             exch.earliest_recv_order_timestamp(),
     | // ...
1225 |     }
1226 | }
     | // ...
1227 | }
```

**Analysis.** **Reviewed verdict — FP.** MultiAssetSingleExchangeBacktest::new requires equal local/exch lengths and creates EventSet for that asset count. The builder performs the same length check. These collections and the event set are private. EventSet::next chooses an event slot evst_no within its timestamp array and derives asset_no = evst_no >> 2. The array has four slots per asset, so asset_no is less than both processor vector lengths. Processor callbacks return timestamps, not an arbitrary routing asset index. The unchecked lookups in goto therefore preserve their bounds on the reviewed initialized paths.

**Supporting source.** [src/backtest/mod.rs line 1097](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/hftbacktest-0.4.0/src/backtest/mod.rs#L1097) · [src/backtest/evs.rs line 54](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/hftbacktest-0.4.0/src/backtest/evs.rs#L54)

#### FP 23 — `next`

- **Crate** `hftbacktest-0.4.0`
- **Safe4U ID** `hftbacktest-0.4.0/src/backtest/evs.rs/next/48`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/hftbacktest-0.4.0/src/backtest/evs.rs#L49)

```text
// src/backtest/evs.rs
  25 | pub struct EventSet {
  26 |     timestamp: AlignedArray<i64, CACHE_LINE_SIZE>,
  27 |     invalid: usize,
  28 |     num_assets: usize,
  29 | }

  31 | impl EventSet {
     | // ...
  49 | pub fn next(&self) -> Option<EventIntent> {
  50 |     if self.invalid == self.num_assets * 2 {
  51 |         return None;
  52 |     }
  53 |     let mut evst_no = 0;
  54 |     let mut timestamp = unsafe { *self.timestamp.get_unchecked(0) }; // <- Safe4U (get_unchecked): `index` must be in bounds for the tree.
  55 |     for (i, &ev_timestamp) in self.timestamp[1..].iter().enumerate() {
  56 |         if ev_timestamp < timestamp {
  57 |             timestamp = ev_timestamp;
  58 |             evst_no = i + 1;
  59 |         }
  60 |     }
  61 |     let asset_no = evst_no >> 2;
  62 |     let ty = unsafe { mem::transmute::<usize, EventIntentKind>(evst_no & 3) };
  63 |     Some(EventIntent {
  64 |         timestamp,
  65 |         asset_no,
  66 |         kind: ty,
  67 |     })
  68 | }
     | // ...
 112 | }
```

**Analysis.** **Reviewed verdict — FP.** The reported access is timestamp.get_unchecked(0). EventSet::new rejects zero assets, then AlignedArray::new rejects a zero length. A positive wrapped num_assets * 4 still creates a nonempty timestamp array, while a zero product panics during construction. The array and its length remain private and are not resized by event update/invalidation methods. Therefore index 0 exists for every successfully constructed EventSet at this access. Other update methods’ unchecked caller-supplied indices are separate findings.

**Supporting source.** [src/backtest/evs.rs line 33](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/hftbacktest-0.4.0/src/backtest/evs.rs#L33)

#### FP 24 — `read_npy`

- **Crate** `hftbacktest-0.4.0`
- **Safe4U ID** `hftbacktest-0.4.0/src/backtest/data/npy/mod.rs/read_npy/167`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/hftbacktest-0.4.0/src/backtest/data/npy/mod.rs#L168)

```text
// src/backtest/data/npy/mod.rs
 168 | pub fn read_npy<R: Read, D: NpyDTyped + Clone>(
 169 |     reader: &mut R,
 170 |     size: usize,
 171 | ) -> std::io::Result<Data<D>> {
 172 |     let mut buf = DataPtr::new(size);
 174 |     let mut read_size = 0;
 175 |     while read_size < size {
 176 |         read_size += reader.read(&mut buf[read_size..])?;
 177 |     }
     | // ...
 221 |             format!("Not aligned with cache line size ({CACHE_LINE_SIZE} bytes)."),
 222 |         ));
 223 |     }
 225 |     let data = unsafe { Data::from_data_ptr(buf, 10 + header_len) }; // <- Safe4U (from_data_ptr): The underlying memory layout must match the layout of type `D`.
 226 |     Ok(data)
 227 | }
```

**Analysis.** **Reviewed verdict — TP.** The generic D: NpyDTyped + POD restriction ensures the declared POD contract, but the safe NpyDTyped::descr method does not bind that description to align_of::<D>(). read_npy only requires the payload offset to be a multiple of CACHE_LINE_SIZE (64). A legitimate POD type with repr(C, align(128)) can supply a matching NPY dtype while the payload starts at offset 64 in a 64-aligned allocation. The returned Data<D> later forms &D in its safe Index implementation without testing alignment. A sufficiently large initialized payload avoids extent errors and still violates D alignment. Thus the from_data_ptr contract is relied on by an actual typed dereference.

**Evidence status.** Executed reproducer confirmed (no RuKLEE rerun for this path). Using a `#[repr(C, align(128))]` `POD` type with `write_npy`, `read_npy_file`, and `&data[0]`, `cargo run` panicked with `misaligned pointer dereference: address must be a multiple of 0x80 but is 0x55bb692ac040` (non-unwinding panic, exit 134), and `MIRIFLAGS="-Zmiri-disable-isolation" cargo miri run` aborted with `Undefined Behavior: constructing invalid value: encountered an unaligned reference (required 128 byte alignment but found 64)`.

**Supporting source.** [src/backtest/data/mod.rs line 98](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/hftbacktest-0.4.0/src/backtest/data/mod.rs#L98) · [src/backtest/data/npy/mod.rs line 214](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/hftbacktest-0.4.0/src/backtest/data/npy/mod.rs#L214)

```text
// src/backtest/data/mod.rs
  98 | 
  99 |     #[inline(always)]
 100 |     fn index(&self, index: usize) -> &Self::Output {
 101 |         let size = size_of::<D>();
 102 |         let i = self.offset + index * size;
 103 |         if i + size > self.ptr.len() {
 104 |             panic!("Out of the size.");
 105 |         }
 106 |         unsafe { &*(self.ptr.at(i) as *const D) }
 107 |     }
 108 | }

// src/backtest/data/npy/mod.rs
 214 |     if header.shape.len() != 1 {
 215 |         return Err(Error::new(ErrorKind::InvalidData, "only 1-d is supported"));
 216 |     }
 217 | 
 218 |     if (10 + header_len) % CACHE_LINE_SIZE != 0 {
 219 |         return Err(Error::new(
 220 |             ErrorKind::InvalidData,
 221 |             format!("Not aligned with cache line size ({CACHE_LINE_SIZE} bytes)."),
 222 |         ));
 223 |     }
 224 | 
 225 |     let data = unsafe { Data::from_data_ptr(buf, 10 + header_len) };
 226 |     Ok(data)
```

### i_triangle-0.26.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/i_triangle-0.26.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/i_triangle-0.26.0/run.log)

#### FP 25 — `update_opposite`

- **Crate** `i_triangle-0.26.0`
- **Safe4U ID** `i_triangle-0.26.0/src/delaunay/triangle.rs/update_opposite/117`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/i_triangle-0.26.0/src/delaunay/triangle.rs#L118)

```text
// src/delaunay/triangle.rs
   4 | pub struct DTriangle {
   5 |     pub index: usize,
   6 |     pub vertices: [DVertex; 3],
   7 |     pub neighbors: [usize; 3],
   8 | }

  10 | impl DTriangle {
     | // ...
  94 | pub fn opposite(&self, neighbor: usize) -> usize {
  95 |     #[cfg(debug_assertions)]
  96 |     {
  97 |         for i in 0..3 {
  98 |             if self.neighbors[i] == neighbor {
  99 |                 return i;
 100 |             }
 101 |         }
 103 |         panic!("Neighbor is not present");
 104 |     }
 106 |     #[cfg(not(debug_assertions))]
 107 |     {
 108 |         for i in 0..2 {
 109 |             if self.neighbors[i] == neighbor {
 110 |                 return i;
 111 |             }
 112 |         }
 114 |         2
 115 |     }
 116 | }
     | // ...
 124 | }

  10 | impl DTriangle {
     | // ...
 118 | pub fn update_opposite(&mut self, old_neighbor: usize, new_neighbor: usize) {
 119 |     let index = self.opposite(old_neighbor);
 120 |     unsafe {
 121 |         *self.neighbors.get_unchecked_mut(index) = new_neighbor; // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
 122 |     }
 123 | }
     | // ...
 124 | }
```

**Analysis.** The opposite helper returns only 0, 1, or 2 on paths that reach the unchecked write.

#### FP 26 — `to_triangulation`

- **Crate** `i_triangle-0.26.0`
- **Safe4U ID** `i_triangle-0.26.0/src/delaunay/delaunay.rs/to_triangulation/13`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/i_triangle-0.26.0/src/delaunay/delaunay.rs#L14)

```text
// src/delaunay/delaunay.rs
   9 | pub struct Delaunay {
  10 |     pub triangles: Vec<DTriangle>,
  11 | }

  13 | impl Delaunay {
     | // ...
  14 | pub fn to_triangulation(&self, shifted: usize) -> Triangulation {
  15 |     let mut indices = vec![NIL_INDEX; 3 * self.triangles.len()];
  16 |     let i_pnt = indices.as_mut_ptr();
  18 |     let mut max_index = 0;
  19 |     let mut j = 0;
  20 |     for triangle in self.triangles.iter() {
  21 |         let a = triangle.vertices[0];
  22 |         let b = triangle.vertices[1];
  23 |         let c = triangle.vertices[2];
  25 |         max_index = max_index.max(c.index).max(a.index.max(b.index));
  27 |         unsafe {
  28 |             *i_pnt.add(j) = a.index + shifted; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing.
  29 |             *i_pnt.add(j + 1) = b.index + shifted; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing.
  30 |             *i_pnt.add(j + 2) = c.index + shifted; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing.
  31 |         }
  32 |         j += 3;
  33 |     }
  35 |     let mut points = vec![IntPoint::ZERO; max_index + 1];
  36 |     let p_pnt = points.as_mut_ptr();
  38 |     for triangle in self.triangles.iter() {
  39 |         let a = triangle.vertices[0];
  40 |         let b = triangle.vertices[1];
  41 |         let c = triangle.vertices[2];
  43 |         unsafe {
  44 |             *p_pnt.add(a.index) = a.point; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing.
  45 |             *p_pnt.add(b.index) = b.point; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing.
  46 |             *p_pnt.add(c.index) = c.point; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing.
  47 |         }
  48 |     }
  50 |     Triangulation { points, indices }
  51 | }
     | // ...
 316 | }
```

**Analysis.** **Reviewed verdict — TP.** The index-output allocation is bounded by the existing Vec<DTriangle> allocation, so j, j+1 and j+2 fit its three-per-triangle allocation on ordinary successful allocations. A different flagged add is genuinely unsafe: Delaunay.triangles and DTriangle.vertices are public, and DVertex::new accepts usize::MAX as its index. With a single such triangle, max_index + 1 wraps to zero in release mode, allocating an empty points vector. p_pnt.add(a.index) and the following write then exceed that allocation. DVertex::empty also supplies the sentinel index usize::MAX through a safe public function. Debug overflow checking panics earlier. This supplies a safe-construction counterexample for the point-output calls at lines 44–46.

**Evidence status.** Executed reproducer confirmed (no RuKLEE rerun for this path). Calling `to_triangulation(0)` on a `Delaunay` containing a single `DTriangle` built with `DVertex::empty()` (`index == usize::MAX`) crashed with SIGSEGV (exit 139) under `cargo run --release`, and aborted under `cargo miri run --release` with `Undefined Behavior: overflowing pointer arithmetic: the total offset in bytes does not fit in an isize` at `src/delaunay/delaunay.rs:44:18`.

**Supporting source.** [src/delaunay/vertex.rs line 3](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/i_triangle-0.26.0/src/delaunay/vertex.rs#L3)

```text
// src/delaunay/vertex.rs
   3 | #[derive(Debug, Clone, Copy)]
   4 | pub struct DVertex {
   5 |     pub(crate) index: usize,
   6 |     pub(crate) point: IntPoint
   7 | }
   8 | 
   9 | impl DVertex {
  10 |     pub const fn empty() -> Self {
  11 |         Self {
  12 |             index: usize::MAX,
  13 |             point: IntPoint::ZERO
  14 |         }
  15 |     }
  16 | 
  17 |     pub fn new(index: usize, point: IntPoint) -> Self {
  18 |         Self { index, point }
  19 |     }
  20 | }
```

#### FP 27 — `add_connections`

- **Crate** `i_triangle-0.26.0`
- **Safe4U ID** `i_triangle-0.26.0/src/monotone/mslice_buffer.rs/add_connections/60`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/i_triangle-0.26.0/src/monotone/mslice_buffer.rs#L61)

```text
// src/monotone/mslice_buffer.rs
  31 | pub(crate) struct MSliceBuffer {
  32 |     vertex_count: usize,
  33 |     edges: Vec<Edge>,
  34 |     vertex_marks: Vec<bool>,
  35 | }

  37 | impl MSliceBuffer {
     | // ...
  61 | pub fn add_connections(&mut self, triangles: &mut [DTriangle]) {
  62 |     let n = triangles.len();
  64 |     for i in 0..n {
  65 |         let mut j0 = 1;
  66 |         let mut j1 = 2;
     | // ...
  74 |         unsafe {
  75 |             let vertices = triangles.get_unchecked(i).vertices;
  76 |             for j2 in 0..3 {
  77 |                 let a = vertices[j1].index;
  78 |                 let b = vertices[j2].index;
  80 |                 if let Some(edge_index) = self.find(a, b) {
  81 |                     let mut edge = self.edges[edge_index];
  83 |                     if edge.triangle.is_nil() {
  84 |                         edge.triangle = i;
  85 |                         edge.edge = j0;
  86 |                         self.edges[edge_index] = edge;
  87 |                     } else {
  88 |                         let triangle = triangles.get_unchecked_mut(i); // <- Safe4U (get_unchecked_mut): The reported check includes this call. The loop index is in bounds.
  89 |                         triangle.neighbors[j0] = edge.triangle;
  91 |                         let neighbor = triangles.get_unchecked_mut(edge.triangle); // <- Safe4U (get_unchecked_mut): `index` must be in bounds for the slice/tree structure.
  92 |                         neighbor.neighbors[edge.edge] = i;
  93 |                     }
  94 |                 }
  95 |                 j0 = j1;
  96 |                 j1 = j2;
  97 |             }
  98 |         }
  99 |     }
 100 | }
     | // ...
 124 | }
```

**Analysis.** **Reviewed verdict — FP.** Both Safe4U explanations accept the access at line 88 because `for i in 0..n` gives `i < n == triangles.len()`. Their `No` verdict concerns the separate access at line 91, whose index is `edge.triangle`.

The production caller constructs a fresh `MSliceBuffer` and calls `add_connections` once with the current triangle slice. Every edge initially has `triangle = NIL_INDEX`. Its first match records the current in-bounds `i` on line 84. Any later match loads that index from the same invocation, and the slice length stays fixed. The loop range bounds the stored value when it is written, while initialization of the fresh buffer ensures the value came from the current slice. The two accesses therefore illustrate both categories. Line 88 relies on the execution-path bound. Line 91 also relies on initialization and preservation of the private edge state.

**Supporting source.** [src/delaunay/triangulate.rs line 125](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/i_triangle-0.26.0/src/delaunay/triangulate.rs#L125)

### jomini-0.27.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/jomini-0.27.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/jomini-0.27.0/run.log)

#### FP 28 — `read_bytes`

- **Crate** `jomini-0.27.0`
- **Safe4U ID** `jomini-0.27.0/src/binary/reader.rs/read_bytes/93`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.** The archived full matrix does report a violation at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jomini-0.27.0/src/binary/reader.rs#L94) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/jomini-0.27.0/full-matrix-results.json)

```text
// src/binary/reader.rs
  44 | pub struct TokenReader<R> {
  45 |     reader: R,
  46 |     buf: BufferWindow,
  47 | }

  60 | impl<R> TokenReader<R>
  61 | where
  62 |     R: Read, {
     | // ...
  94 | pub fn read_bytes(&mut self, bytes: usize) -> Result<&[u8], ReaderError> {
  95 |     while self.buf.window_len() < bytes {
  96 |         match self.buf.fill_buf(&mut self.reader) {
  97 |             Ok(0) => return Err(self.lex_error(LexError::Eof)),
  98 |             Ok(_) => {}
  99 |             Err(e) => return Err(self.buffer_error(e)),
 100 |         }
 101 |     }
 103 |     let input = unsafe { std::slice::from_raw_parts(self.buf.start, bytes) }; // <- Safe4U (from_raw_parts): `len * mem::size_of::<T>()` must be no larger than `isize::MAX`.
 104 |     self.buf.advance(bytes);
 105 |     Ok(input)
 106 | }
     | // ...
 257 | }
```

[BufferWindow source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jomini-0.27.0/src/buffer.rs#L4)

```text
// src/buffer.rs
   4 | #[derive(Debug)]
   5 | pub struct BufferWindow {
   6 |     pub buf: Box<[u8]>,
   7 | 
   8 |     start_buf: *const u8,
   9 | 
  10 |     // start of window into buffer
  11 |     pub start: *const u8,
  12 | 
  13 |     // end of window into buffer
  14 |     pub end: *const u8,
  15 | 
  16 |     // number of consumed bytes from prior reads
  17 |     pub prior_reads: usize,
  18 | }

  25 | impl BufferWindow {
  26 |     #[inline]
  27 |     pub fn from_slice(data: &[u8]) -> Self {
  28 |         Self {
  29 |             buf: Box::new([]),
  30 |             start_buf: data.as_ptr(),
  31 |             start: data.as_ptr(),
  32 |             end: data.as_ptr_range().end,
  33 |             prior_reads: 0,
  34 |         }
  35 |     }
     | // ...
  55 |     #[inline]
  56 |     pub fn window_len(&self) -> usize {
  57 |         unsafe { self.end.offset_from(self.start) as usize }
  58 |     }
     | // ...
 112 | }

 168 | impl BufferWindowBuilder {
     | // ...
 181 |     #[inline]
 182 |     pub fn build(self) -> BufferWindow {
 183 |         let init_len = self.buffer_len;
 184 |         let buf = self
 185 |             .buffer
 186 |             .unwrap_or_else(|| vec![0; init_len].into_boxed_slice());
 187 |         let start = buf.as_ptr_range().start;
 188 |         let end = buf.as_ptr_range().start;
 189 |         let start_buf = start;
 190 |         BufferWindow {
 191 |             buf,
 192 |             start,
 193 |             start_buf,
 194 |             end,
 195 |             prior_reads: 0,
 196 |         }
 197 |     }
 198 | }
```

**Analysis.** **Reviewed verdict — FP for the reported length bound.** Safe4U flags only the `isize::MAX` byte-length limit at `from_raw_parts` on line 103. The slice constructor initializes the window from the input slice, and the boxed-buffer constructor starts with an empty window. For an ordered window within its backing allocation, `window_len()` is the nonnegative distance from `start` to `end`, which fits in `isize`. The loop can reach line 103 only when `bytes <= self.buf.window_len()`, so the requested byte length also fits. [Rust slice safety contract](https://doc.rust-lang.org/std/slice/fn.from_raw_parts.html#safety)

**Refill and archive evidence.** A refill that violates a pointer precondition fails first in `fill_buf`. The archive records readable-range and allocation-containment findings at line 103. The reported `isize::MAX` condition remains satisfied on a valid window. [Supporting source for `fill_buf`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jomini-0.27.0/src/buffer.rs#L84) · [Archived verdicts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/jomini-0.27.0/violations.json#L29)

#### FP 29 — `next`

- **Crate** `jomini-0.27.0`
- **Safe4U ID** `jomini-0.27.0/src/binary/reader.rs/next/230`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.** The archived full matrix does report a violation at a matching operation. The archive has a passing rerun at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jomini-0.27.0/src/binary/reader.rs#L231) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/jomini-0.27.0/full-matrix-results.json)

```text
// src/binary/reader.rs
  44 | pub struct TokenReader<R> {
  45 |     reader: R,
  46 |     buf: BufferWindow,
  47 | }

  60 | impl<R> TokenReader<R>
  61 | where
  62 |     R: Read, {
     | // ...
 231 | pub fn next(&mut self) -> Result<Option<Token>, ReaderError> {
 232 |     let window = unsafe { std::slice::from_raw_parts(self.buf.start, self.buf.window_len()) }; // <- Safe4U (from_raw_parts): `data` must be non-null and properly aligned, including for zero-length slices and slices of zero-sized types.
 233 |     match read_token(window) {
 234 |         Ok((tok, new_data)) => {
 235 |             self.buf.advance_to(new_data.as_ptr());
 236 |             Ok(Some(tok))
 237 |         }
 238 |         Err(LexError::Eof) => self.refill_next(),
 239 |         Err(e) => Err(self.lex_error(e)),
 240 |     }
 241 | }
     | // ...
 257 | }
```

**Analysis.** **Reviewed verdict — FP.** The Safe4U No obligation here is non-nullness/alignment. Both BufferWindow::from_slice and BufferWindowBuilder::build initialize start with a slice/Box as_ptr, which is non-null even for empty allocations. Alignment for u8 is one. Cursor updates derive pointers from these allocations, and fill_buf resets start from buf.as_ptr. The separate unchecked Read-count bug can corrupt end and the window length, but does not show a null/misaligned start at this CStr-free byte-slice operation. The archived violation concerns other obligations at the same call, so it cannot establish this particular Safe4U claim.

**Supporting source.** [src/buffer.rs line 26](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jomini-0.27.0/src/buffer.rs#L26) · [src/buffer.rs line 182](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jomini-0.27.0/src/buffer.rs#L182)

#### FP 30 — `read_bytes`

- **Crate** `jomini-0.27.0`
- **Safe4U ID** `jomini-0.27.0/src/text/reader.rs/read_bytes/510`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.** The archived full matrix does report a violation at a matching operation.
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jomini-0.27.0/src/text/reader.rs#L511) · [RuKLEE run matrix](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/ruklee-full/jomini-0.27.0/full-matrix-results.json)

```text
// src/text/reader.rs
 103 | pub struct TokenReader<R> {
 104 |     reader: R,
 105 |     buf: BufferWindow,
 106 |     utf8: Utf8Bom,
 107 | }

 121 | impl<R> TokenReader<R>
 122 | where
 123 |     R: Read, {
     | // ...
 511 | pub fn read_bytes(&mut self, bytes: usize) -> Result<&[u8], ReaderError> {
 512 |     while self.buf.window_len() < bytes {
 513 |         match self.buf.fill_buf(&mut self.reader) {
 514 |             Ok(0) => return Err(self.eof_error()),
 515 |             Ok(_) => {}
 516 |             Err(e) => return Err(self.buffer_error(e)),
 517 |         }
 518 |     }
 520 |     let input = unsafe { std::slice::from_raw_parts(self.buf.start, bytes) }; // <- Safe4U (from_raw_parts): `len * mem::size_of::<T>()` must be no larger than `isize::MAX`.
 521 |     self.buf.advance(bytes);
 522 |     Ok(input)
 523 | }
     | // ...
 806 | }
```

**Analysis.** **Reviewed verdict — FP.** The flagged obligation is the isize bound on the raw byte-slice length. The public read_bytes loop admits bytes only when bytes <= the current window length. For a slice-backed or correctly refilled buffer that extent is at most its allocation size and hence isize::MAX. This is the text counterpart of FP 28. A safe Read returning an excessive count exposes the earlier fill_buf pointer-addition defect, which must be recorded as that first fault. The absence of a duplicate local isize check does not independently establish this length violation on a valid window.

**Supporting source.** [src/buffer.rs line 100](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/jomini-0.27.0/src/buffer.rs#L100)

### revm-interpreter-10.0.3

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/revm-interpreter-10.0.3/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/revm-interpreter-10.0.3/run.log)

#### FP 31 — `step`

- **Crate** `revm-interpreter-10.0.3`
- **Safe4U ID** `revm-interpreter-10.0.3/src/interpreter.rs/step/349`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-API match in the additional 27 TP reports.** Related same-function reference row 130 reports core::raw pointer dereference. [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/interpreter.rs#L350)

```text
// src/interpreter.rs
  23 | pub struct Interpreter {
  24 |     /// The current instruction pointer.
  25 |     pub instruction_pointer: *const u8,
  26 |     /// The gas state.
  27 |     pub gas: Gas,
  28 |     /// Contract information and invoking data
  29 |     pub contract: Contract,
  30 |     /// The execution control flag. If this is not set to `Continue`, the interpreter will stop
  31 |     /// execution.
  32 |     pub instruction_result: InstructionResult,
  33 |     /// Currently run Bytecode that instruction result will point to.
  34 |     /// Bytecode is owned by the contract.
  35 |     pub bytecode: Bytes,
  36 |     /// Whether we are Interpreting the Ethereum Object Format (EOF) bytecode.
  37 |     /// This is local field that is set from `contract.is_eof()`.
  38 |     pub is_eof: bool,
  39 |     /// Is init flag for eof create
  40 |     pub is_eof_init: bool,
  41 |     /// Shared memory.
  42 |     ///
  43 |     /// Note: This field is only set while running the interpreter loop.
  44 |     /// Otherwise it is taken and replaced with empty shared memory.
  45 |     pub shared_memory: SharedMemory,
  46 |     /// Stack.
  47 |     pub stack: Stack,
  48 |     /// EOF function stack.
  49 |     pub function_stack: FunctionStack,
  50 |     /// The return data buffer for internal calls.
  51 |     /// It has multi usage:
  52 |     ///
  53 |     /// * It contains the output bytes of call sub call.
  54 |     /// * When this interpreter finishes execution it contains the output bytes of this contract.
  55 |     pub return_data_buffer: Bytes,
  56 |     /// Whether the interpreter is in "staticcall" mode, meaning no state changes can happen.
  57 |     pub is_static: bool,
  58 |     /// Actions that the EVM should do.
  59 |     ///
  60 |     /// Set inside CALL or CREATE instructions and RETURN or REVERT instructions. Additionally those instructions will set
  61 |     /// InstructionResult to CallOrCreate/Return/Revert so we know the reason.
  62 |     pub next_action: InterpreterAction,
  63 | }

  71 | impl Interpreter {
     | // ...
 350 | pub(crate) fn step<FN, H: Host + ?Sized>(&mut self, instruction_table: &[FN; 256], host: &mut H)
 351 | where
 352 |     FN: Fn(&mut Interpreter, &mut H),
 353 | {
     | // ...
 355 |     let opcode = unsafe { *self.instruction_pointer };
     | // ...
 360 |     self.instruction_pointer = unsafe { self.instruction_pointer.offset(1) }; // <- Safe4U (offset): If the computed offset is non-zero, the entire memory range between `self` and the resulting pointer must lie within the bounds of that allocated object.
     | // ...
 363 |     (instruction_table[opcode as usize])(self, host)
 364 | }
     | // ...
 409 | }
```

**Analysis.** **Reviewed verdict — FP.** At this exact offset(1), the immediately preceding opcode dereference must have read an initialized byte within its allocation on every defined execution. Advancing from such a byte to the next byte or one-past is valid. No callback or pointer assignment occurs between those statements. A caller can corrupt the public instruction_pointer field, but an invalid dereference then fails before the increment. RuKLEE reference row 130 concerns that earlier raw dereference. It is a real distinct operation and does not establish the Safe4U offset claim.

#### FP 32 — `print_eof_code`

- **Crate** `revm-interpreter-10.0.3`
- **Safe4U ID** `revm-interpreter-10.0.3/src/opcode/eof_printer.rs/print_eof_code/1`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/opcode/eof_printer.rs#L2)

`print_eof_code` walks EOF bytecode, prints decoded instructions and their immediate values, and prints each relative offset in an `RJUMPV` jump table.

```text
// src/opcode/eof_printer.rs
   1 | #[cfg(feature = "std")]
   2 | pub fn print_eof_code(code: &[u8]) {
   3 |     use super::*;
   4 |     use crate::instructions::utility::read_i16;
   5 |     use revm_primitives::hex;
     | // ...
   8 |     let mut i = 0;
   9 |     while i < code.len() {
  10 |         let op = code[i];
  11 |         let opcode = &OPCODE_INFO_JUMPTABLE[op as usize];
  12 |
  13 |         let Some(opcode) = opcode else {
  14 |             println!("Unknown opcode: 0x{:02X}", op);
  15 |             i += 1;
  16 |             continue;
  17 |         };
  18 |
  19 |         if opcode.immediate_size() != 0 {
  20 |             // check if the opcode immediate are within the bounds of the code
  21 |             if i + opcode.immediate_size() as usize >= code.len() {
  22 |                 println!("Malformed code: immediate out of bounds");
  23 |                 break;
  24 |             }
  25 |         }
     | // ...
  37 |         let mut rjumpv_additional_immediates = 0;
  38 |         if op == RJUMPV {
  39 |             let max_index = code[i + 1] as usize;
  40 |             let len = max_index + 1;
  41 |             // and max_index+1 is to get size of vtable as index starts from 0.
  42 |             rjumpv_additional_immediates = len * 2;
  43 |
  44 |             // +1 is for max_index byte
  45 |             if i + 1 + rjumpv_additional_immediates >= code.len() {
  46 |                 println!("Malformed code: immediate out of bounds");
  47 |                 break;
  48 |             }
  49 |
  50 |             for vtablei in 0..len {
  51 |                 let offset = unsafe { read_i16(code.as_ptr().add(i + 2 + 2 * vtablei)) } as isize; // <- Safe4U (add): The computed byte offset `count * size_of::<T>()` must fit in `isize` without overflowing.
  52 |                 println!("RJUMPV[{vtablei}]: 0x{offset:04X} ({offset})");
  53 |             }
  54 |         }
  55 |
  56 |         i += 1 + opcode.immediate_size() as usize + rjumpv_additional_immediates;
  57 |     }
  58 | }
```

[RJUMPV opcode declaration](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/opcode.rs#L666)

```text
// src/opcode.rs
 268 | impl OpCodeInfo {
     | // ...
 324 |     /// Returns the size of the immediate value in bytes.
 325 |     #[inline]
 326 |     pub const fn immediate_size(&self) -> u8 {
 327 |         self.immediate_size
 328 |     }
 329 | }
     | // ...
 338 | /// Sets the immediate bytes number.
 339 | ///
 340 | /// RJUMPV is special case where the bytes len is depending on bytecode value,
 341 | /// for RJUMPV size will be set to one byte while minimum is two.
 342 | #[inline]
 343 | pub const fn immediate_size(mut op: OpCodeInfo, n: u8) -> OpCodeInfo {
 344 |     op.immediate_size = n;
 345 |     op
 346 | }
     | // ...
 666 |     0xE2 => RJUMPV   => control::rjumpv => stack_io(1, 0), immediate_size(1);
```

**Analysis.** **Reviewed verdict — FP.** At line 11, `print_eof_code` indexes `OPCODE_INFO_JUMPTABLE` with the opcode byte. The `opcodes!` macro builds the array from declarations like the one above. For opcode `0xE2`, the `immediate_size(1)` modifier stores `1` in the metadata field that `opcode.immediate_size()` returns. [Table-building macro](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/opcode.rs#L385) · [Setter](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/opcode.rs#L338) · [Getter](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/opcode.rs#L324)

The value `1` describes the fixed `max_index` byte immediately after the opcode. The remaining immediate bytes form a variable-length table of signed 16-bit offsets. [EIP-4200 encoding specification](https://eips.ethereum.org/EIPS/eip-4200#specification)

```text
[0xE2][max_index: 1 byte][max_index + 1 offsets, 2 bytes each]
```

The generic immediate-size check at lines 19–25 establishes `i + 1 < code.len()` before line 39 reads `max_index`. Since that byte is a `u8`, `len = max_index + 1` lies in `1..=256`. The `RJUMPV`-specific check then verifies that the variable-length table fits before the loop reads any offsets.

The loop starts from `i < code.len() <= isize::MAX`. Computing the table bound adds at most 513 to `i`, which fits in `usize`. Line 45 exits if the table’s last byte, at `i + 1 + 2 * len`, is outside the slice. For any `vtablei < len`, the two-byte read ends at `i + 3 + 2 * vtablei <= i + 1 + 2 * len < code.len()`. Thus the byte offset passed to `add` fits in `isize`, and both bytes consumed by `read_i16` are inside the slice. [Two-byte read helper](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/instructions/utility.rs#L1)

#### FP 33 — `dupn`

- **Crate** `revm-interpreter-10.0.3`
- **Safe4U ID** `revm-interpreter-10.0.3/src/instructions/stack.rs/dupn/53`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/instructions/stack.rs#L54)

```text
// src/instructions/stack.rs
  54 | pub fn dupn<H: Host + ?Sized>(interpreter: &mut Interpreter, _host: &mut H) {
  55 |     require_eof!(interpreter);
  56 |     gas!(interpreter, gas::VERYLOW);
  57 |     let imm = unsafe { *interpreter.instruction_pointer };
  58 |     if let Err(result) = interpreter.stack.dup(imm as usize + 1) {
  59 |         interpreter.instruction_result = result;
  60 |     }
  61 |     interpreter.instruction_pointer = unsafe { interpreter.instruction_pointer.offset(1) }; // <- Safe4U (offset): If the computed offset is non-zero, `self` must be derived from a pointer to some allocated object.
  62 | }

// src/interpreter.rs
  23 | pub struct Interpreter {
  24 |     /// The current instruction pointer.
  25 |     pub instruction_pointer: *const u8,
  26 |     /// The gas state.
  27 |     pub gas: Gas,
  28 |     /// Contract information and invoking data
  29 |     pub contract: Contract,
  30 |     /// The execution control flag. If this is not set to `Continue`, the interpreter will stop
  31 |     /// execution.
  32 |     pub instruction_result: InstructionResult,
  33 |     /// Currently run Bytecode that instruction result will point to.
  34 |     /// Bytecode is owned by the contract.
  35 |     pub bytecode: Bytes,
  36 |     /// Whether we are Interpreting the Ethereum Object Format (EOF) bytecode.
  37 |     /// This is local field that is set from `contract.is_eof()`.
  38 |     pub is_eof: bool,
  39 |     /// Is init flag for eof create
  40 |     pub is_eof_init: bool,
  41 |     /// Shared memory.
  42 |     ///
  43 |     /// Note: This field is only set while running the interpreter loop.
  44 |     /// Otherwise it is taken and replaced with empty shared memory.
  45 |     pub shared_memory: SharedMemory,
  46 |     /// Stack.
  47 |     pub stack: Stack,
  48 |     /// EOF function stack.
  49 |     pub function_stack: FunctionStack,
  50 |     /// The return data buffer for internal calls.
  51 |     /// It has multi usage:
  52 |     ///
  53 |     /// * It contains the output bytes of call sub call.
  54 |     /// * When this interpreter finishes execution it contains the output bytes of this contract.
  55 |     pub return_data_buffer: Bytes,
  56 |     /// Whether the interpreter is in "staticcall" mode, meaning no state changes can happen.
  57 |     pub is_static: bool,
  58 |     /// Actions that the EVM should do.
  59 |     ///
  60 |     /// Set inside CALL or CREATE instructions and RETURN or REVERT instructions. Additionally those instructions will set
  61 |     /// InstructionResult to CallOrCreate/Return/Revert so we know the reason.
  62 |     pub next_action: InterpreterAction,
  63 | }
```

**Analysis.** **Reviewed verdict — FP.** dupn reads the immediate through instruction_pointer before the flagged offset(1), then only calls Stack::dup, which has no access to the interpreter bytecode/pointer. On a defined execution the pointer therefore still denotes a valid byte, and incrementing by one is in bounds or one-past. An invalid public pointer is an earlier raw-read defect. EOF mode alone is insufficient to prove the read valid, but the offset after a valid read is safe.

#### FP 34 — `exchange`

- **Crate** `revm-interpreter-10.0.3`
- **Safe4U ID** `revm-interpreter-10.0.3/src/instructions/stack.rs/exchange/73`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/instructions/stack.rs#L74)

```text
// src/instructions/stack.rs
  74 | pub fn exchange<H: Host + ?Sized>(interpreter: &mut Interpreter, _host: &mut H) {
  75 |     require_eof!(interpreter);
  76 |     gas!(interpreter, gas::VERYLOW);
  77 |     let imm = unsafe { *interpreter.instruction_pointer };
  78 |     let n = (imm >> 4) + 1;
  79 |     let m = (imm & 0x0F) + 1;
  80 |     if let Err(result) = interpreter.stack.exchange(n as usize, m as usize) {
  81 |         interpreter.instruction_result = result;
  82 |     }
  84 |     interpreter.instruction_pointer = unsafe { interpreter.instruction_pointer.offset(1) }; // <- Safe4U (offset): If the computed offset is non-zero, the entire memory range between `self` and the resulting pointer must lie within the bounds of that allocated object.
  85 | }

// src/interpreter.rs
  23 | pub struct Interpreter {
  24 |     /// The current instruction pointer.
  25 |     pub instruction_pointer: *const u8,
  26 |     /// The gas state.
  27 |     pub gas: Gas,
  28 |     /// Contract information and invoking data
  29 |     pub contract: Contract,
  30 |     /// The execution control flag. If this is not set to `Continue`, the interpreter will stop
  31 |     /// execution.
  32 |     pub instruction_result: InstructionResult,
  33 |     /// Currently run Bytecode that instruction result will point to.
  34 |     /// Bytecode is owned by the contract.
  35 |     pub bytecode: Bytes,
  36 |     /// Whether we are Interpreting the Ethereum Object Format (EOF) bytecode.
  37 |     /// This is local field that is set from `contract.is_eof()`.
  38 |     pub is_eof: bool,
  39 |     /// Is init flag for eof create
  40 |     pub is_eof_init: bool,
  41 |     /// Shared memory.
  42 |     ///
  43 |     /// Note: This field is only set while running the interpreter loop.
  44 |     /// Otherwise it is taken and replaced with empty shared memory.
  45 |     pub shared_memory: SharedMemory,
  46 |     /// Stack.
  47 |     pub stack: Stack,
  48 |     /// EOF function stack.
  49 |     pub function_stack: FunctionStack,
  50 |     /// The return data buffer for internal calls.
  51 |     /// It has multi usage:
  52 |     ///
  53 |     /// * It contains the output bytes of call sub call.
  54 |     /// * When this interpreter finishes execution it contains the output bytes of this contract.
  55 |     pub return_data_buffer: Bytes,
  56 |     /// Whether the interpreter is in "staticcall" mode, meaning no state changes can happen.
  57 |     pub is_static: bool,
  58 |     /// Actions that the EVM should do.
  59 |     ///
  60 |     /// Set inside CALL or CREATE instructions and RETURN or REVERT instructions. Additionally those instructions will set
  61 |     /// InstructionResult to CallOrCreate/Return/Revert so we know the reason.
  62 |     pub next_action: InterpreterAction,
  63 | }
```

**Analysis.** **Reviewed verdict — FP.** This instruction handler first dereferences instruction_pointer and later advances the same pointer by one. Stack::exchange only receives the stack and cannot mutate that bytecode pointer or its owning bytes. A valid immediate-byte read therefore justifies a one-past increment. Corrupting the public pointer can fail at the earlier dereference, and Stack::exchange has separate arithmetic obligations. Neither establishes this Safe4U offset(1) claim.

#### FP 35 — `eofcreate`

- **Crate** `revm-interpreter-10.0.3`
- **Safe4U ID** `revm-interpreter-10.0.3/src/instructions/contract.rs/eofcreate/17`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/revm-interpreter-10.0.3/src/instructions/contract.rs#L18)

```text
// src/instructions/contract.rs
  18 | pub fn eofcreate<H: Host + ?Sized>(interpreter: &mut Interpreter, _host: &mut H) {
  19 |     require_eof!(interpreter);
  20 |     require_non_staticcall!(interpreter);
  21 |     gas!(interpreter, EOF_CREATE_GAS);
  22 |     let initcontainer_index = unsafe { *interpreter.instruction_pointer };
  23 |     pop!(interpreter, value, salt, data_offset, data_size);
     | // ...
  78 |             input,
  79 |         )),
  80 |     };
  82 |     interpreter.instruction_pointer = unsafe { interpreter.instruction_pointer.offset(1) }; // <- Safe4U (offset): If the computed offset is non-zero, the entire memory range between `self` and the resulting pointer must lie within the bounds of that allocated object.
  83 | }

// src/interpreter.rs
  23 | pub struct Interpreter {
  24 |     /// The current instruction pointer.
  25 |     pub instruction_pointer: *const u8,
  26 |     /// The gas state.
  27 |     pub gas: Gas,
  28 |     /// Contract information and invoking data
  29 |     pub contract: Contract,
  30 |     /// The execution control flag. If this is not set to `Continue`, the interpreter will stop
  31 |     /// execution.
  32 |     pub instruction_result: InstructionResult,
  33 |     /// Currently run Bytecode that instruction result will point to.
  34 |     /// Bytecode is owned by the contract.
  35 |     pub bytecode: Bytes,
  36 |     /// Whether we are Interpreting the Ethereum Object Format (EOF) bytecode.
  37 |     /// This is local field that is set from `contract.is_eof()`.
  38 |     pub is_eof: bool,
  39 |     /// Is init flag for eof create
  40 |     pub is_eof_init: bool,
  41 |     /// Shared memory.
  42 |     ///
  43 |     /// Note: This field is only set while running the interpreter loop.
  44 |     /// Otherwise it is taken and replaced with empty shared memory.
  45 |     pub shared_memory: SharedMemory,
  46 |     /// Stack.
  47 |     pub stack: Stack,
  48 |     /// EOF function stack.
  49 |     pub function_stack: FunctionStack,
  50 |     /// The return data buffer for internal calls.
  51 |     /// It has multi usage:
  52 |     ///
  53 |     /// * It contains the output bytes of call sub call.
  54 |     /// * When this interpreter finishes execution it contains the output bytes of this contract.
  55 |     pub return_data_buffer: Bytes,
  56 |     /// Whether the interpreter is in "staticcall" mode, meaning no state changes can happen.
  57 |     pub is_static: bool,
  58 |     /// Actions that the EVM should do.
  59 |     ///
  60 |     /// Set inside CALL or CREATE instructions and RETURN or REVERT instructions. Additionally those instructions will set
  61 |     /// InstructionResult to CallOrCreate/Return/Revert so we know the reason.
  62 |     pub next_action: InterpreterAction,
  63 | }
```

**Analysis.** **Reviewed verdict — FP.** eofcreate reads the immediate before the flagged offset(1). The body checks/decodes the selected subcontainer, manipulates stack, gas and shared memory, and constructs an action without replacing the active instruction_pointer or its owning bytecode. It does not invoke a callback that can invalidate that bytecode. Every defined execution reaching the final increment thus retains the allocation containing the byte just read, and the result is in bounds or one-past. Malformed state can cause an earlier raw read or checked error, which is a distinct operation.

### rust-crypto-0.2.36

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/rust-crypto-0.2.36/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/rust-crypto-0.2.36/run.log)

#### FP 36 — `xor_keystream`

- **Crate** `rust-crypto-0.2.36`
- **Safe4U ID** `rust-crypto-0.2.36/src/cryptoutil.rs/xor_keystream/177`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/rust-crypto-0.2.36/src/cryptoutil.rs#L178)

```text
// src/cryptoutil.rs
 178 | pub fn xor_keystream(dst: &mut[u8], plaintext: &[u8], keystream: &[u8]) {
 179 |     assert!(dst.len() == plaintext.len());
 180 |     assert!(plaintext.len() <= keystream.len());
     | // ...
 183 |     let p = plaintext.as_ptr();
 184 |     let k = keystream.as_ptr();
 185 |     let d = dst.as_mut_ptr();
 186 |     for i in 0isize..plaintext.len() as isize {
 187 |         unsafe{ *d.offset(i) = *p.offset(i) ^ *k.offset(i) }; // <- Safe4U (offset): The offset in bytes, `count * size_of::<T>()`, must fit in an `isize` without overflowing.
 188 |     }
 189 | }
```

**Analysis.** The byte offset is bounded by the valid plaintext slice length. Length checks extend that bound to the destination and keystream.

#### FP 37 — `copy_memory`

- **Crate** `rust-crypto-0.2.36`
- **Safe4U ID** `rust-crypto-0.2.36/src/cryptoutil.rs/copy_memory/192`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/rust-crypto-0.2.36/src/cryptoutil.rs#L193)

```text
// src/cryptoutil.rs
 193 | pub fn copy_memory(src: &[u8], dst: &mut [u8]) {
 194 |     assert!(dst.len() >= src.len());
 195 |     unsafe {
 196 |         let srcp = src.as_ptr();
 197 |         let dstp = dst.as_mut_ptr();
 198 |         ptr::copy_nonoverlapping(srcp, dstp, src.len()); // <- Safe4U (copy_nonoverlapping): The regions `[src, src.add(count * size_of::<T>()))` and `[dst, dst.add(count * size_of::<T>()))` must not overlap.
 199 |     }
 200 | }
```

**Analysis.** **Reviewed verdict — FP.** Safe4U questions whether the copied regions overlap. Valid Rust borrows through `src: &[u8]` and `dst: &mut [u8]` guarantee disjointness for the ranges used by the copy. The length assertion separately ensures the destination has enough bytes.

### shaman-0.1.0

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/shaman-0.1.0/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/shaman-0.1.0/run.log)

#### FP 38 — `xor_keystream`

- **Crate** `shaman-0.1.0`
- **Safe4U ID** `shaman-0.1.0/src/cryptoutil.rs/xor_keystream/177`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/shaman-0.1.0/src/cryptoutil.rs#L178)

```text
// src/cryptoutil.rs
 178 | pub fn xor_keystream(dst: &mut[u8], plaintext: &[u8], keystream: &[u8]) {
 179 |     assert!(dst.len() == plaintext.len());
 180 |     assert!(plaintext.len() <= keystream.len());
     | // ...
 183 |     let p = plaintext.as_ptr();
 184 |     let k = keystream.as_ptr();
 185 |     let d = dst.as_mut_ptr();
 186 |     for i in (0isize..plaintext.len() as isize) {
 187 |         unsafe{ *d.offset(i) = *p.offset(i) ^ *k.offset(i) }; // <- Safe4U (offset): The offset in bytes, `count * size_of::<T>()`, must fit in an `isize` without overflowing.
 188 |     }
 189 | }
```

**Analysis.** The byte offset is bounded by the valid plaintext slice length. Length checks extend that bound to the destination and keystream.

#### FP 39 — `copy_memory`

- **Crate** `shaman-0.1.0`
- **Safe4U ID** `shaman-0.1.0/src/cryptoutil.rs/copy_memory/192`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/shaman-0.1.0/src/cryptoutil.rs#L193)

```text
// src/cryptoutil.rs
 193 | pub fn copy_memory(src: &[u8], dst: &mut [u8]) {
 194 |     assert!(dst.len() >= src.len());
 195 |     unsafe {
 196 |         let srcp = src.as_ptr();
 197 |         let dstp = dst.as_mut_ptr();
 198 |         ptr::copy_nonoverlapping(srcp, dstp, src.len()); // <- Safe4U (copy_nonoverlapping): The regions `[src, src.add(count * size_of::<T>()))` and `[dst, dst.add(count * size_of::<T>()))` must not overlap.
 199 |     }
 200 | }
```

**Analysis.** **Reviewed verdict — FP.** Safe4U questions whether the copied regions overlap. Valid Rust borrows through `src: &[u8]` and `dst: &mut [u8]` guarantee disjointness for the ranges used by the copy. The length assertion separately ensures the destination has enough bytes.

### talc-5.0.3

[Raw alerts](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/talc-5.0.3/results.json) · [Run log](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/eval/safe4u-gpt5mini/talc-5.0.3/run.log)

#### FP 40 — `min_first_heap_layout`

- **Crate** `talc-5.0.3`
- **Safe4U ID** `talc-5.0.3/src/lib.rs/min_first_heap_layout/83`
- **RuKLEE** **No exact shared [`list1`](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md) row for this Safe4U alert.**
- **Additional 27 check** **No same-function/API match in the additional 27 TP reports.** [27-row table](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/docs/eval/ruklee-full-tp.md#list1-rows-outside-the-188-ruklee-matches)

[Source](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/talc-5.0.3/src/lib.rs#L84)

```text
// src/lib.rs
  84 | pub const fn min_first_heap_layout<B: base::binning::Binning>() -> ::core::alloc::Layout {
  85 |     let size = B::BIN_COUNT as usize * core::mem::size_of::<usize>();
  87 |     let max_overhead = crate::base::CHUNK_UNIT;
  89 |     unsafe {
  90 |         ::core::alloc::Layout::from_size_align_unchecked( // <- Safe4U (from_size_align_unchecked): `size` and `align` must satisfy `Layout::from_size_align`'s preconditions.
  91 |             size + max_overhead,
  92 |             core::mem::align_of::<usize>(),
  93 |         )
  94 |     }
  95 | }
```

[Binning and DefaultBinning](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/talc-5.0.3/src/base/binning.rs#L30) · [Array bitfield](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/talc-5.0.3/src/base/bitfield.rs#L91) · [CHUNK_UNIT](https://github.com/BurtonQin/UnSAT-Rust/blob/fe3f3c44d8c3cf8a59a5b43ea67c2cd5bdf9b1bf/benchmark/safe4u/talc-5.0.3/src/base/chunk.rs#L25)

```text
// src/base/binning.rs
  30 | pub trait Binning: Sized {
     | // ...
  39 |     type AvailabilityBitField: BitField;
  40 |
  41 |     /// The number of bins [`Talc`](crate::base::Talc) needs to set up.
  42 |     ///
  43 |     /// This must not exceed `Self::AvailabilityBitField::BITS`.
     | // ...
  58 |     const BIN_COUNT: u32 = Self::AvailabilityBitField::BITS;
     | // ...
 115 | pub struct DefaultBinning;
 116 | impl Binning for DefaultBinning {
 117 |     type AvailabilityBitField = [usize; 3]; // super::bitfield::TwoLevelBitField<usize, usize, 3>;
 118 |
 119 |     const BIN_COUNT: u32 = Self::AvailabilityBitField::BITS - 1;
 120 |
 121 |     #[inline]
 122 |     fn size_to_bin(size: usize) -> u32 {
 123 |         if cfg!(target_pointer_width = "64") {
 124 |             linear_extent_then_linearly_divided_exponential_binning::<8, 4>(size)
 125 |         } else if cfg!(target_pointer_width = "32") {
 126 |             linear_extent_then_linearly_divided_exponential_binning::<4, 4>(size)
 127 |         } else {
 128 |             panic!("only 64-bit and 32-bit architectures are currently supported")
 129 |         }
 130 |     }
 131 | }
```

```text
// src/base/bitfield.rs
  89 | impl_bitfield_for_integer!(usize, tzcnt::tzcnt_usize);
  90 |
  91 | impl<const N: usize, B: BitField> BitField for [B; N] {
  92 |     const BITS: u32 = B::BITS * N as u32;
```

```text
// src/base/chunk.rs
  25 | /// The minimum size and alignment that Talc will use for chunks.
  26 | ///
  27 | /// It may situationally take on other values in the future.
  28 | pub const CHUNK_UNIT: usize = size_of::<usize>() * 4;
```

**Analysis.** **Reviewed verdict — FP on x86-64.** The size calculation is `B::BIN_COUNT * size_of::<usize>() + CHUNK_UNIT`. The default strategy uses a three-word bitfield with one spare bit. The generic function accepts other strategies through the safe `Binning` trait.

| Pointer width | `DefaultBinning::BIN_COUNT` | `CHUNK_UNIT` | Default layout size |
|---|---:|---:|---:|
| 32-bit | 95 | 16 bytes | 396 bytes |
| 64-bit | 191 | 32 bytes | 1,560 bytes |

On x86-64, even the largest `u32` bin count gives an aligned size below `isize::MAX`. On 32-bit, the default layout also fits. For a sufficiently large custom binning, the computed size can reach 2 GiB and still fit in `usize`. The size then exceeds 32-bit `isize::MAX`, violating the precondition of `Layout::from_size_align_unchecked` even with arithmetic overflow checks enabled. The documented bitfield capacity bound allows counts beyond the 32-bit layout limit. The 32-bit branch in `DefaultBinning` shows that the crate supports that pointer width. This is a source-level finding for 32-bit configurations. [Rust layout safety contract](https://doc.rust-lang.org/std/alloc/struct.Layout.html#method.from_size_align_unchecked)

## False-positive categories

Boqin’s review classifies 29 of the 105 alerts as false positives, using the x86-64 verdict for FP 40. Categories follow the evidence for the condition Safe4U questioned. FP 27 appears in classes 1 and 2 because its two callsites rely on different invariants. FP numbers refer to Shihao’s numbered entries.

| Category | Alerts in category | Numbered analyses | Examples |
|---|---:|---|---|
| 1. Checks on the execution path establish the invariant | 13 | [FP 3](#fp-3--get), [FP 4](#fp-4--get), [FP 5](#fp-5--get), [FP 6](#fp-6--get), [FP 9](#fp-9--get), [FP 11](#fp-11--get), [FP 25](#fp-25--update_opposite), [FP 27](#fp-27--add_connections), [FP 28](#fp-28--read_bytes), [FP 30](#fp-30--read_bytes), [FP 32](#fp-32--print_eof_code), [FP 36](#fp-36--xor_keystream), [FP 38](#fp-38--xor_keystream) | Arrow2 checks the index before the unchecked read. Jomini reaches `from_raw_parts` only after the requested length fits within the current window. |
| 2. Construction establishes an invariant that safe operations preserve | 8 | [FP 17](#fp-17--format), [FP 18](#fp-18--name), [FP 19](#fp-19--child), [FP 20](#fp-20--into_library_owned_string), [FP 22](#fp-22--goto), [FP 23](#fp-23--next), [FP 27](#fp-27--add_connections), [FP 29](#fp-29--next) | Arrow2’s schema retains the backing allocation and derives the child count from it. In FP 27, a fresh buffer stores indices from the current triangle slice. |
| 3. A prior valid access establishes the pointer bound | 4 | [FP 31](#fp-31--step), [FP 33](#fp-33--dupn), [FP 34](#fp-34--exchange), [FP 35](#fp-35--eofcreate) | Revm reads a byte before advancing the same pointer by one. A valid read establishes that the advance ends within the allocation or one byte past its end. |
| 4. Safety comment imposes an overly strict bound | 1 | [FP 2](#fp-2--slice) | `NullArray::slice` allows a slice to end at the original length. The operation updates the logical length. |
| 5. Type and platform bounds establish the limit | 1 | [FP 40](#fp-40--min_first_heap_layout) | On x86-64, the `u32` bin count in talc keeps the computed layout size within `isize::MAX`. |
| 6. Rust borrowing guarantees disjointness | 2 | [FP 37](#fp-37--copy_memory), [FP 39](#fp-39--copy_memory) | The shared source slice and exclusive destination slice rule out overlapping copy ranges. |
| 7. Foreign API contract guarantees the returned pointer | 1 | [FP 21](#fp-21--reg_name) | Capstone supplies a library-owned register-name string when its return value is non-null. |
| **Category assignments** | **30** | | |
| **Distinct FP alerts** | **29** | | |
