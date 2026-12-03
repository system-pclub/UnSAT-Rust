# Safe4U: true-positive unsafe callsites

86 of the 215 rows in `list1` are found by Safe4U (GPT-5-mini, `eval/safe4u-gpt5mini/`). A row counts as found when Safe4U marks the caller function `unsound` and answers `No` for the contract of the same unsafe API. The function must also be in the caller's module file and, for methods, in an `impl` or `trait` block of the caller's type.

- Safe4U reports a function, not a callsite. The callsite is each line in that function body that names the unsafe API.
- Paths are relative to `benchmark/safe4u/`; line numbers can differ from `benchmark/ruklee/` where the copies were changed for compilation.
- **Row** is the line number in `list1`. **Safe4U sample** is the `sample_label` in `results.json`.

| crate | TP |
|---|---:|
| arrow2-0.18.0 | 1 |
| azul-css-0.0.8 | 2 |
| bitm-0.4.2 | 2 |
| cyberex-0.3.12 | 4 |
| falcon_capstone-0.5.2 | 1 |
| fast-able-1.11.17 | 1 |
| fast-float-0.2.0 | 6 |
| file_mmap-0.20.0 | 2 |
| grubbnet-0.1.7 | 2 |
| hftbacktest-0.4.0 | 3 |
| i_tree-0.9.0 | 2 |
| i_triangle-0.26.0 | 5 |
| jh-0.1.0 | 2 |
| jomini-0.27.0 | 4 |
| lurk-cli-0.3.8 | 1 |
| memmap-0.7.0 | 2 |
| meshopt-0.3.0 | 6 |
| parsepatch-0.3.1 | 1 |
| ptr_hash-0.1.1 | 2 |
| revm-interpreter-10.0.3 | 8 |
| roqoqo-quest-0.14.4 | 1 |
| rust-crypto-0.2.36 | 13 |
| shaman-0.1.0 | 12 |
| splay_tree-0.3.1 | 2 |
| stackvector-1.1.1 | 1 |
| **total** | **86** |

| row | callsite | caller | unsafe API | Safe4U sample |
|---:|---|---|---|---|
| 22 | `arrow2-0.18.0/src/offset.rs:149` | `offset::Offsets::last` | `std::hint::unreachable_unchecked` | `arrow2-0.18.0/src/offset.rs/last/145` |
| 23 | `azul-css-0.0.8/src/corety.rs:517` | `corety::U8Vec::copy_from_bytes` | `core::slice::from_raw_parts` | `azul-css-0.0.8/src/corety.rs/copy_from_bytes/508` |
| 24 | `azul-css-0.0.8/src/corety.rs:517` | `corety::U8Vec::copy_from_bytes` | `std::ptr::const_ptr::add` | `azul-css-0.0.8/src/corety.rs/copy_from_bytes/508` |
| 28 | `bitm-0.4.2/src/rank_select/mod.rs:328`<br>`bitm-0.4.2/src/rank_select/mod.rs:330` | `rank_select::RankSimple::try_rank` | `core::slice::get_unchecked` | `bitm-0.4.2/src/rank_select/mod.rs/try_rank/322` |
| 29 | `bitm-0.4.2/src/rank_select/select.rs:115` | `rank_select::select::select64` | `core::slice::get_unchecked` | `bitm-0.4.2/src/rank_select/select.rs/select64/93` |
| 34 | `cyberex-0.3.12/src/void.rs:93` | `void::delete` | `std::boxed::Box::from_raw` | `cyberex-0.3.12/src/void.rs/delete/91` |
| 36 | `cyberex-0.3.12/src/xffi/sto.rs:17` | `xffi::sto::cchar_to_string` | `std::ffi::CStr::from_ptr` | `cyberex-0.3.12/src/xffi/sto.rs/cchar_to_string/12` |
| 37 | `cyberex-0.3.12/src/xffi/xtr.rs:10` | `xffi::xtr::string_to_buffer` | `std::ptr::copy_nonoverlapping` | `cyberex-0.3.12/src/xffi/xtr.rs/string_to_buffer/2` |
| 38 | `cyberex-0.3.12/src/xffi/xtr.rs:11` | `xffi::xtr::string_to_buffer` | `std::ptr::add` | `cyberex-0.3.12/src/xffi/xtr.rs/string_to_buffer/2` |
| 41 | `falcon_capstone-0.5.2/src/capstone.rs:394` | `capstone::InstrBuf::get` | `std::ptr::add` | `falcon_capstone-0.5.2/src/capstone.rs/get/385` |
| 42 | `fast-able-1.11.17/src/vec.rs:184` | `vec::SyncVec::get_uncheck` | `core::slice::get_unchecked` | `fast-able-1.11.17/src/vec.rs/get_uncheck/182` |
| 43 | `fast-float-0.2.0/src/common.rs:78` | `common::AsciiStr::check_len` | `std::ptr::add` | `fast-float-0.2.0/src/common.rs/check_len/76` |
| 44 | `fast-float-0.2.0/src/common.rs:96` | `common::AsciiStr::read_u64` | `std::ptr::copy_nonoverlapping` | `fast-float-0.2.0/src/common.rs/read_u64/90` |
| 45 | `fast-float-0.2.0/src/common.rs:23` | `common::AsciiStr::step_by` | `std::ptr::const_ptr::add` | `fast-float-0.2.0/src/common.rs/step_by/21` |
| 46 | `fast-float-0.2.0/src/common.rs:110` | `common::ByteSlice::get_at` | `core::slice::get_unchecked` | `fast-float-0.2.0/src/common.rs/get_at/108` |
| 47 | `fast-float-0.2.0/src/common.rs:165` | `common::ByteSlice::read_u64` | `std::ptr::copy_nonoverlapping` | `fast-float-0.2.0/src/common.rs/read_u64/159` |
| 48 | `fast-float-0.2.0/src/common.rs:174` | `common::ByteSlice::write_u64` | `std::ptr::copy_nonoverlapping` | `fast-float-0.2.0/src/common.rs/write_u64/169` |
| 49 | `file_mmap-0.20.0/src/lib.rs:85` | `FileMmap::write` | `std::ptr::offset` | `file_mmap-0.20.0/src/lib.rs/write/82` |
| 50 | `file_mmap-0.20.0/src/lib.rs:85` | `FileMmap::write` | `std::slice::from_raw_parts_mut` | `file_mmap-0.20.0/src/lib.rs/write/82` |
| 51 | `grubbnet-0.1.7/src/buffer.rs:24` | `buffer::NetworkBuffer::drain` | `std::ptr::copy` | `grubbnet-0.1.7/src/buffer.rs/drain/20` |
| 52 | `grubbnet-0.1.7/src/buffer.rs:25`<br>`grubbnet-0.1.7/src/buffer.rs:27`<br>`grubbnet-0.1.7/src/buffer.rs:31` | `buffer::NetworkBuffer::drain` | `std::ptr::offset` | `grubbnet-0.1.7/src/buffer.rs/drain/20` |
| 54 | `hftbacktest-0.4.0/src/backtest/data/mod.rs:162` | `backtest::data::DataPtr::at` | `std::ptr::add` | `hftbacktest-0.4.0/src/backtest/data/mod.rs/at/159` |
| 64 | `hftbacktest-0.4.0/src/utils/aligned.rs:48`<br>`hftbacktest-0.4.0/src/utils/aligned.rs:49`<br>`hftbacktest-0.4.0/src/utils/aligned.rs:51` | `utils::aligned::AlignedArray::new` | `std::alloc::alloc` | `hftbacktest-0.4.0/src/utils/aligned.rs/new/37` |
| 65 | `hftbacktest-0.4.0/src/utils/aligned.rs:48` | `utils::aligned::AlignedArray::new` | `std::alloc::Layout::from_size_align_unchecked` | `hftbacktest-0.4.0/src/utils/aligned.rs/new/37` |
| 70 | `i_tree-0.9.0/src/tree.rs:72` | `tree::Tree::mut_node` | `core::slice::get_unchecked_mut` | `i_tree-0.9.0/src/tree.rs/mut_node/69` |
| 71 | `i_tree-0.9.0/src/tree.rs:65` | `tree::Tree::node` | `core::slice::get_unchecked` | `i_tree-0.9.0/src/tree.rs/node/62` |
| 72 | `i_triangle-0.26.0/src/delaunay/delaunay.rs:75`<br>`i_triangle-0.26.0/src/delaunay/delaunay.rs:84`<br>`i_triangle-0.26.0/src/delaunay/delaunay.rs:86`<br>`i_triangle-0.26.0/src/delaunay/delaunay.rs:87`<br>`i_triangle-0.26.0/src/delaunay/delaunay.rs:125` | `delaunay::delaunay::Delaunay::build` | `core::slice::get_unchecked` | `i_triangle-0.26.0/src/delaunay/delaunay.rs/build/56` |
| 73 | `i_triangle-0.26.0/src/delaunay/delaunay.rs:77` | `delaunay::delaunay::Delaunay::build` | `core::slice::get_unchecked_mut` | `i_triangle-0.26.0/src/delaunay/delaunay.rs/build/56` |
| 74 | `i_triangle-0.26.0/src/delaunay/triangle.rs:13` | `delaunay::triangle::DTriangle::neighbor_by_order` | `core::slice::get_unchecked` | `i_triangle-0.26.0/src/delaunay/triangle.rs/neighbor_by_order/10` |
| 75 | `i_triangle-0.26.0/src/delaunay/triangle.rs:19` | `delaunay::triangle::DTriangle::vertex_by_order` | `core::slice::get_unchecked` | `i_triangle-0.26.0/src/delaunay/triangle.rs/vertex_by_order/16` |
| 76 | `i_triangle-0.26.0/src/monotone/mslice_buffer.rs:44`<br>`i_triangle-0.26.0/src/monotone/mslice_buffer.rs:45`<br>`i_triangle-0.26.0/src/monotone/mslice_buffer.rs:48` | `monotone::mslice_buffer::MSliceBuffer::new` | `core::slice::get_unchecked_mut` | `i_triangle-0.26.0/src/monotone/mslice_buffer.rs/new/37` |
| 77 | `jh-0.1.0/src/compressor.rs:113`<br>`jh-0.1.0/src/compressor.rs:114`<br>`jh-0.1.0/src/compressor.rs:115`<br>`jh-0.1.0/src/compressor.rs:136`<br>`jh-0.1.0/src/compressor.rs:137`<br>`jh-0.1.0/src/compressor.rs:138` | `compressor::f8_impl` | `core::ptr::offset` | `jh-0.1.0/src/compressor.rs/f8_impl/97` |
| 78 | `jh-0.1.0/src/compressor.rs:112`<br>`jh-0.1.0/src/compressor.rs:113`<br>`jh-0.1.0/src/compressor.rs:114`<br>`jh-0.1.0/src/compressor.rs:115`<br>`jh-0.1.0/src/compressor.rs:135`<br>`jh-0.1.0/src/compressor.rs:136`<br>`jh-0.1.0/src/compressor.rs:137`<br>`jh-0.1.0/src/compressor.rs:138` | `compressor::f8_impl` | `core::ptr::read_unaligned` | `jh-0.1.0/src/compressor.rs/f8_impl/97` |
| 79 | `jomini-0.27.0/src/buffer.rs:45` | `buffer::BufferWindow::advance` | `std::ptr::add` | `jomini-0.27.0/src/buffer.rs/advance/43` |
| 82 | `jomini-0.27.0/src/buffer.rs:74` | `buffer::BufferWindow::get` | `std::ptr::offset_from` | `jomini-0.27.0/src/buffer.rs/get/70` |
| 83 | `jomini-0.27.0/src/buffer.rs:75` | `buffer::BufferWindow::get` | `std::slice::from_raw_parts` | `jomini-0.27.0/src/buffer.rs/get/70` |
| 84 | `jomini-0.27.0/src/buffer.rs:52` | `buffer::BufferWindow::window` | `std::slice::from_raw_parts` | `jomini-0.27.0/src/buffer.rs/window/50` |
| 86 | `lurk-cli-0.3.8/src/arch/mod.rs:77` | `arch::read_string` | `std::ptr::offset` | `lurk-cli-0.3.8/src/arch/mod.rs/read_string/69` |
| 87 | `memmap-0.7.0/src/unix.rs:121`<br>`memmap-0.7.0/src/unix.rs:122`<br>`memmap-0.7.0/src/unix.rs:123`<br>`memmap-0.7.0/src/unix.rs:126` | `unix::MmapInner::flush` | `std::ptr::offset` | `memmap-0.7.0/src/unix.rs/flush/120` |
| 88 | `memmap-0.7.0/src/unix.rs:134`<br>`memmap-0.7.0/src/unix.rs:135`<br>`memmap-0.7.0/src/unix.rs:136`<br>`memmap-0.7.0/src/unix.rs:140` | `unix::MmapInner::flush_async` | `std::ptr::mut_ptr::offset` | `memmap-0.7.0/src/unix.rs/flush_async/133` |
| 90 | `meshopt-0.3.0/src/optimize.rs:166` | `optimize::optimize_overdraw_in_place` | `std::ptr::add` | `meshopt-0.3.0/src/optimize.rs/optimize_overdraw_in_place/158` |
| 91 | `meshopt-0.3.0/src/shadow.rs:12` | `shadow::generate_shadow_indices` | `std::ptr::add` | `meshopt-0.3.0/src/shadow.rs/generate_shadow_indices/8` |
| 92 | `meshopt-0.3.0/src/simplify.rs:39` | `simplify::simplify` | `std::ptr::add` | `meshopt-0.3.0/src/simplify.rs/simplify/28` |
| 93 | `meshopt-0.3.0/src/simplify.rs:198` | `simplify::simplify_sloppy` | `std::ptr::add` | `meshopt-0.3.0/src/simplify.rs/simplify_sloppy/188` |
| 94 | `meshopt-0.3.0/src/simplify.rs:114` | `simplify::simplify_with_locks` | `std::ptr::add` | `meshopt-0.3.0/src/simplify.rs/simplify_with_locks/103` |
| 95 | `meshopt-0.3.0/src/utilities.rs:188` | `utilities::VertexDataAdapter::pos_ptr` | `std::ptr::add` | `meshopt-0.3.0/src/utilities.rs/pos_ptr/184` |
| 97 | `parsepatch-0.3.1/src/parser.rs:182` | `parser::LineReader::parse_numbers` | `core::slice::get_unchecked` | `parsepatch-0.3.1/src/parser.rs/parse_numbers/179` |
| 98 | `ptr_hash-0.1.1/src/tiny_ef.rs:36` | `tiny_ef::TinyEf::index` | `core::slice::get_unchecked` | `ptr_hash-0.1.1/src/tiny_ef.rs/index/33` |
| 99 | `ptr_hash-0.1.1/src/util.rs:11` | `util::prefetch_index` | `std::ptr::add` | `ptr_hash-0.1.1/src/util.rs/prefetch_index/9` |
| 122 | `revm-interpreter-10.0.3/src/instructions/control.rs:11`<br>`revm-interpreter-10.0.3/src/instructions/control.rs:14` | `instructions::control::rjump` | `std::ptr::offset` | `revm-interpreter-10.0.3/src/instructions/control.rs/rjump/7` |
| 123 | `revm-interpreter-10.0.3/src/instructions/control.rs:23`<br>`revm-interpreter-10.0.3/src/instructions/control.rs:25`<br>`revm-interpreter-10.0.3/src/instructions/control.rs:28` | `instructions::control::rjumpi` | `std::ptr::offset` | `revm-interpreter-10.0.3/src/instructions/control.rs/rjumpi/16` |
| 124 | `revm-interpreter-10.0.3/src/instructions/control.rs:38`<br>`revm-interpreter-10.0.3/src/instructions/control.rs:40`<br>`revm-interpreter-10.0.3/src/instructions/control.rs:43`<br>`revm-interpreter-10.0.3/src/instructions/control.rs:47`<br>`revm-interpreter-10.0.3/src/instructions/control.rs:48`<br>`revm-interpreter-10.0.3/src/instructions/control.rs:53` | `instructions::control::rjumpv` | `std::ptr::offset` | `revm-interpreter-10.0.3/src/instructions/control.rs/rjumpv/30` |
| 125 | `revm-interpreter-10.0.3/src/instructions/stack.rs:37` | `instructions::stack::push` | `std::ptr::add` | `revm-interpreter-10.0.3/src/instructions/stack.rs/push/24` |
| 126 | `revm-interpreter-10.0.3/src/instructions/stack.rs:32` | `instructions::stack::push` | `std::slice::from_raw_parts` | `revm-interpreter-10.0.3/src/instructions/stack.rs/push/24` |
| 128 | `revm-interpreter-10.0.3/src/interpreter.rs:135` | `interpreter::Interpreter::load_eof_code` | `std::ptr::add` | `revm-interpreter-10.0.3/src/interpreter.rs/load_eof_code/125` |
| 129 | `revm-interpreter-10.0.3/src/interpreter.rs:343` | `interpreter::Interpreter::program_counter` | `std::ptr::offset_from` | `revm-interpreter-10.0.3/src/interpreter.rs/program_counter/339` |
| 133 | `revm-interpreter-10.0.3/src/interpreter/stack.rs:283` | `interpreter::stack::Stack::exchange` | `std::ptr::sub` | `revm-interpreter-10.0.3/src/interpreter/stack.rs/exchange/268` |
| 144 | `roqoqo-quest-0.14.4/src/quest_bindings.rs:267`<br>`roqoqo-quest-0.14.4/src/quest_bindings.rs:268`<br>`roqoqo-quest-0.14.4/src/quest_bindings.rs:270`<br>`roqoqo-quest-0.14.4/src/quest_bindings.rs:271` | `quest_bindings::ComplexMatrixN::set` | `std::ptr::add` | `roqoqo-quest-0.14.4/src/quest_bindings.rs/set/258` |
| 146 | `rust-crypto-0.2.36/src/cryptoutil.rs:46` | `cryptoutil::write_u64v_le` | `core::slice::get_unchecked` | `rust-crypto-0.2.36/src/cryptoutil.rs/write_u64v_le/41` |
| 147 | `rust-crypto-0.2.36/src/cryptoutil.rs:45` | `cryptoutil::write_u64v_le` | `core::slice::get_unchecked_mut` | `rust-crypto-0.2.36/src/cryptoutil.rs/write_u64v_le/41` |
| 148 | `rust-crypto-0.2.36/src/cryptoutil.rs:83` | `cryptoutil::write_u32v_le` | `core::slice::get_unchecked` | `rust-crypto-0.2.36/src/cryptoutil.rs/write_u32v_le/78` |
| 149 | `rust-crypto-0.2.36/src/cryptoutil.rs:82` | `cryptoutil::write_u32v_le` | `core::slice::get_unchecked_mut` | `rust-crypto-0.2.36/src/cryptoutil.rs/write_u32v_le/78` |
| 150 | `rust-crypto-0.2.36/src/cryptoutil.rs:98` | `cryptoutil::read_u64v_be` | `core::slice::get_unchecked` | `rust-crypto-0.2.36/src/cryptoutil.rs/read_u64v_be/93` |
| 151 | `rust-crypto-0.2.36/src/cryptoutil.rs:97` | `cryptoutil::read_u64v_be` | `core::slice::get_unchecked_mut` | `rust-crypto-0.2.36/src/cryptoutil.rs/read_u64v_be/93` |
| 153 | `rust-crypto-0.2.36/src/cryptoutil.rs:114` | `cryptoutil::read_u64v_le` | `core::slice::get_unchecked` | `rust-crypto-0.2.36/src/cryptoutil.rs/read_u64v_le/109` |
| 154 | `rust-crypto-0.2.36/src/cryptoutil.rs:113` | `cryptoutil::read_u64v_le` | `core::slice::get_unchecked_mut` | `rust-crypto-0.2.36/src/cryptoutil.rs/read_u64v_le/109` |
| 156 | `rust-crypto-0.2.36/src/cryptoutil.rs:130` | `cryptoutil::read_u32v_be` | `core::slice::get_unchecked` | `rust-crypto-0.2.36/src/cryptoutil.rs/read_u32v_be/125` |
| 157 | `rust-crypto-0.2.36/src/cryptoutil.rs:129` | `cryptoutil::read_u32v_be` | `core::slice::get_unchecked_mut` | `rust-crypto-0.2.36/src/cryptoutil.rs/read_u32v_be/125` |
| 159 | `rust-crypto-0.2.36/src/cryptoutil.rs:146` | `cryptoutil::read_u32v_le` | `core::slice::get_unchecked` | `rust-crypto-0.2.36/src/cryptoutil.rs/read_u32v_le/141` |
| 160 | `rust-crypto-0.2.36/src/cryptoutil.rs:145` | `cryptoutil::read_u32v_le` | `core::slice::get_unchecked_mut` | `rust-crypto-0.2.36/src/cryptoutil.rs/read_u32v_le/141` |
| 165 | `rust-crypto-0.2.36/src/util.rs:50`<br>`rust-crypto-0.2.36/src/util.rs:51` | `util::fixed_time_eq` | `core::slice::get_unchecked` | `rust-crypto-0.2.36/src/util.rs/fixed_time_eq/42` |
| 166 | `shaman-0.1.0/src/cryptoutil.rs:46` | `cryptoutil::write_u64v_le` | `core::slice::get_unchecked` | `shaman-0.1.0/src/cryptoutil.rs/write_u64v_le/41` |
| 167 | `shaman-0.1.0/src/cryptoutil.rs:45` | `cryptoutil::write_u64v_le` | `core::slice::get_unchecked_mut` | `shaman-0.1.0/src/cryptoutil.rs/write_u64v_le/41` |
| 168 | `shaman-0.1.0/src/cryptoutil.rs:83` | `cryptoutil::write_u32v_le` | `core::slice::get_unchecked` | `shaman-0.1.0/src/cryptoutil.rs/write_u32v_le/78` |
| 169 | `shaman-0.1.0/src/cryptoutil.rs:82` | `cryptoutil::write_u32v_le` | `core::slice::get_unchecked_mut` | `shaman-0.1.0/src/cryptoutil.rs/write_u32v_le/78` |
| 170 | `shaman-0.1.0/src/cryptoutil.rs:98` | `cryptoutil::read_u64v_be` | `core::slice::get_unchecked` | `shaman-0.1.0/src/cryptoutil.rs/read_u64v_be/93` |
| 171 | `shaman-0.1.0/src/cryptoutil.rs:97` | `cryptoutil::read_u64v_be` | `core::slice::get_unchecked_mut` | `shaman-0.1.0/src/cryptoutil.rs/read_u64v_be/93` |
| 173 | `shaman-0.1.0/src/cryptoutil.rs:114` | `cryptoutil::read_u64v_le` | `core::slice::get_unchecked` | `shaman-0.1.0/src/cryptoutil.rs/read_u64v_le/109` |
| 174 | `shaman-0.1.0/src/cryptoutil.rs:113` | `cryptoutil::read_u64v_le` | `core::slice::get_unchecked_mut` | `shaman-0.1.0/src/cryptoutil.rs/read_u64v_le/109` |
| 176 | `shaman-0.1.0/src/cryptoutil.rs:130` | `cryptoutil::read_u32v_be` | `core::slice::get_unchecked` | `shaman-0.1.0/src/cryptoutil.rs/read_u32v_be/125` |
| 177 | `shaman-0.1.0/src/cryptoutil.rs:129` | `cryptoutil::read_u32v_be` | `core::slice::get_unchecked_mut` | `shaman-0.1.0/src/cryptoutil.rs/read_u32v_be/125` |
| 179 | `shaman-0.1.0/src/cryptoutil.rs:146` | `cryptoutil::read_u32v_le` | `core::slice::get_unchecked` | `shaman-0.1.0/src/cryptoutil.rs/read_u32v_le/141` |
| 180 | `shaman-0.1.0/src/cryptoutil.rs:145` | `cryptoutil::read_u32v_le` | `core::slice::get_unchecked_mut` | `shaman-0.1.0/src/cryptoutil.rs/read_u32v_le/141` |
| 184 | `splay_tree-0.3.1/src/tree_core.rs:425` | `tree_core::Tree::node_mut` | `core::slice::get_unchecked_mut` | `splay_tree-0.3.1/src/tree_core.rs/node_mut/423` |
| 185 | `splay_tree-0.3.1/src/tree_core.rs:422` | `tree_core::Tree::node_ref` | `core::slice::get_unchecked` | `splay_tree-0.3.1/src/tree_core.rs/node_ref/420` |
| 191 | `stackvector-1.1.1/src/lib.rs:754` | `StackVec::insert_from_slice` | `std::ptr::copy_nonoverlapping` | `stackvector-1.1.1/src/lib.rs/insert_from_slice/746` |

## Not counted

Safe4U flags these functions, but for a different unsafe API than the `list1` rows for the same function:

- `arrow2-0.18.0/src/offset.rs` `start_end`: Safe4U flags `start_end_unchecked`; row 20 is `get_unchecked`.
- `revm-interpreter-10.0.3/src/interpreter.rs` `step`: Safe4U flags `offset`; row 130 is a raw-pointer dereference.
- `revm-interpreter-10.0.3/src/instructions/stack.rs` `exchange`: Safe4U flags `offset`; rows 133–134 are `sub` and `swap_nonoverlapping` in `Stack::exchange`.

## Counting check

The crate summary sums to 86 and agrees with all 86 distinct reference row IDs in the detail table. Those rows map to 65 distinct `sample_label` values across 25 crates. A function alert can map to more than one reference row. The 188 local RuKLEE matches share 76 reference rows covering 57 distinct Safe4U function alerts. [RuKLEE TP file](ruklee-full-tp.md)

[The comparison spreadsheet](https://docs.google.com/spreadsheets/d/1R66-C7AFCoK7d3IbhbMm297010pAjeG7TAM-0EKW4iQ/edit?gid=1239422964#gid=1239422964) also gives 65 Safe4U TP overall. Comparing its counts with distinct labels in this table gives four per-crate differences.

| Crate | Spreadsheet TP | Distinct Safe4U samples in this table |
|---|---:|---:|
| arrow2 | 5 | 1 |
| fast-float | 1 | 6 |
| i_triangle | 6 | 4 |
| stackvector | 0 | 1 |

The other 26 benchmark crates agree at the function-alert level. The spreadsheet reports 40 FP alerts in aggregate.
