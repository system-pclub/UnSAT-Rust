# RuKLEE full: true-positive unsafe callsites

The published RuKLEE TP count is **215**, the sum of the 30 crate rows in [comparison spreadsheet](https://docs.google.com/spreadsheets/d/1R66-C7AFCoK7d3IbhbMm297010pAjeG7TAM-0EKW4iQ/edit?gid=1239422964#gid=1239422964). The local comparison matches **188 of the 215 reference rows** to archived violations by crate, caller, and unsafe API. The second table records the evidence available for the remaining 27 rows.

- Results: `eval/ruklee-full/<crate>/violations.json`. For azul-css, jomini and revm-interpreter, `eval/ruklee-full-list1/<crate>/violations.json` (only the list1 callsites were run). qwt uses the `violation` rows of the in-progress rerun's `full-matrix-results.json`.
- Paths are relative to `benchmark/ruklee/`. **Callsite** is the unsafe call RuKLEE reported. **Attributed site** is the unsafe call inside a followed helper or macro body, when there is one.
- **Row** is the line number in `list1`.

| crate | TP |
|---|---:|
| aegis-0.9.12 | 19 |
| arrow2-0.18.0 | 3 |
| azul-css-0.0.8 | 3 |
| bitm-0.4.2 | 6 |
| cyberex-0.3.12 | 4 |
| falcon_capstone-0.5.2 | 1 |
| fast-able-1.11.17 | 1 |
| fast-float-0.2.0 | 6 |
| file_mmap-0.20.0 | 2 |
| grubbnet-0.1.7 | 2 |
| halo2curves-axiom-0.7.0 | 1 |
| hftbacktest-0.4.0 | 12 |
| hugepage-rs-0.1.0 | 4 |
| i_tree-0.9.0 | 2 |
| i_triangle-0.26.0 | 4 |
| jh-0.1.0 | 2 |
| jomini-0.27.0 | 4 |
| lurk-cli-0.3.8 | 1 |
| memmap-0.7.0 | 3 |
| meshopt-0.3.0 | 7 |
| parsepatch-0.3.1 | 1 |
| ptr_hash-0.1.1 | 23 |
| qwt-0.2.0 | 1 |
| revm-interpreter-10.0.3 | 8 |
| roqoqo-quest-0.14.4 | 2 |
| rust-crypto-0.2.36 | 20 |
| shaman-0.1.0 | 18 |
| splay_tree-0.3.1 | 1 |
| stackvector-1.1.1 | 15 |
| talc-5.0.3 | 12 |
| **total** | **188** |

| row | callsite | attributed site | caller | unsafe API |
|---:|---|---|---|---|
| 1 | `aegis-0.9.12/src/c/aegis128l.rs:303` |  | `c::aegis128l::Aegis128LMac::new` | `std::mem::MaybeUninit::assume_init` |
| 2 | `aegis-0.9.12/src/c/aegis128l.rs:321` |  | `c::aegis128l::Aegis128LMac::new_with_nonce` | `std::mem::MaybeUninit::assume_init` |
| 3 | `aegis-0.9.12/src/c/aegis128x2.rs:326` |  | `c::aegis128x2::Aegis128X2Mac::new_with_nonce` | `std::mem::MaybeUninit::assume_init` |
| 4 | `aegis-0.9.12/src/c/aegis128x4.rs:325` |  | `c::aegis128x4::Aegis128X4Mac::new_with_nonce` | `std::mem::MaybeUninit::assume_init` |
| 5 | `aegis-0.9.12/src/c/aegis256.rs:321` |  | `c::aegis256::Aegis256Mac::new_with_nonce` | `std::mem::MaybeUninit::assume_init` |
| 6 | `aegis-0.9.12/src/c/aegis256x2.rs:325` |  | `c::aegis256x2::Aegis256X2Mac::new_with_nonce` | `std::mem::MaybeUninit::assume_init` |
| 7 | `aegis-0.9.12/src/c/aegis256x4.rs:325` |  | `c::aegis256x4::Aegis256X4Mac::new_with_nonce` | `std::mem::MaybeUninit::assume_init` |
| 8 | `aegis-0.9.12/src/c/aegis128l.rs:258` |  | `<c::aegis128l::Aegis128LMac as std::clone::Clone>::clone` | `std::mem::MaybeUninit::assume_init` |
| 9 | `aegis-0.9.12/src/c/aegis128x2.rs:263` |  | `<c::aegis128x2::Aegis128X2Mac as std::clone::Clone>::clone` | `std::mem::MaybeUninit::assume_init` |
| 10 | `aegis-0.9.12/src/c/aegis128x2.rs:308` |  | `c::aegis128x2::Aegis128X2Mac::new` | `std::mem::MaybeUninit::assume_init` |
| 11 | `aegis-0.9.12/src/c/aegis128x4.rs:262` |  | `<c::aegis128x4::Aegis128X4Mac as std::clone::Clone>::clone` | `std::mem::MaybeUninit::assume_init` |
| 12 | `aegis-0.9.12/src/c/aegis128x4.rs:307` |  | `c::aegis128x4::Aegis128X4Mac::new` | `std::mem::MaybeUninit::assume_init` |
| 13 | `aegis-0.9.12/src/c/aegis256.rs:258` |  | `<c::aegis256::Aegis256Mac as std::clone::Clone>::clone` | `std::mem::MaybeUninit::assume_init` |
| 14 | `aegis-0.9.12/src/c/aegis256.rs:303` |  | `c::aegis256::Aegis256Mac::new` | `std::mem::MaybeUninit::assume_init` |
| 15 | `aegis-0.9.12/src/c/aegis256x2.rs:262` |  | `<c::aegis256x2::Aegis256X2Mac as std::clone::Clone>::clone` | `std::mem::MaybeUninit::assume_init` |
| 16 | `aegis-0.9.12/src/c/aegis256x2.rs:307` |  | `c::aegis256x2::Aegis256X2Mac::new` | `std::mem::MaybeUninit::assume_init` |
| 17 | `aegis-0.9.12/src/c/aegis256x4.rs:262` |  | `<c::aegis256x4::Aegis256X4Mac as std::clone::Clone>::clone` | `std::mem::MaybeUninit::assume_init` |
| 18 | `aegis-0.9.12/src/c/aegis256x4.rs:307` |  | `c::aegis256x4::Aegis256X4Mac::new` | `std::mem::MaybeUninit::assume_init` |
| 19 | `aegis-0.9.12/src/c/raf/scratch.rs:15` |  | `c::raf::scratch::ScratchBuf::new` | `std::alloc::alloc_zeroed` |
| 20 | `arrow2-0.18.0/src/offset.rs:160` | `arrow2-0.18.0/src/offset.rs:169`<br>`arrow2-0.18.0/src/offset.rs:170` | `offset::Offsets::start_end` | `core::slice::get_unchecked` |
| 21 | `arrow2-0.18.0/src/compute/sort/row/mod.rs:274` |  | `compute::sort::row::Rows::row_unchecked` | `core::slice::get_unchecked` |
| 22 | `arrow2-0.18.0/src/offset.rs:149` |  | `offset::Offsets::last` | `std::hint::unreachable_unchecked` |
| 23 | `azul-css-0.0.8/src/corety.rs:517` |  | `corety::U8Vec::copy_from_bytes` | `core::slice::from_raw_parts` |
| 24 | `azul-css-0.0.8/src/corety.rs:517` |  | `corety::U8Vec::copy_from_bytes` | `std::ptr::const_ptr::add` |
| 25 | `azul-css-0.0.8/src/css.rs:319` |  | `css::BoxorStatic::drop` | `std::boxed::Box::<T>::from_raw` |
| 28 | `bitm-0.4.2/src/rank_select/mod.rs:328`<br>`bitm-0.4.2/src/rank_select/mod.rs:330` |  | `rank_select::RankSimple::try_rank` | `core::slice::get_unchecked` |
| 29 | `bitm-0.4.2/src/rank_select/select.rs:115` |  | `rank_select::select::select64` | `core::slice::get_unchecked` |
| 30 | `bitm-0.4.2/src/rank_select/mod.rs:210`<br>`bitm-0.4.2/src/rank_select/mod.rs:211`<br>`bitm-0.4.2/src/rank_select/mod.rs:216` |  | `<rank_select::RankSelect101111 as rank_select::Rank>::try_rank` | `core::slice::get_unchecked` |
| 31 | `bitm-0.4.2/src/rank_select/select.rs:361`<br>`bitm-0.4.2/src/rank_select/select.rs:364`<br>`bitm-0.4.2/src/rank_select/select.rs:366` | `bitm-0.4.2/src/rank_select/select.rs:152`<br>`bitm-0.4.2/src/rank_select/select.rs:240`<br>`bitm-0.4.2/src/rank_select/select.rs:284` | `<rank_select::select::BinaryRankSearch as rank_select::select::SelectForRank101111>::select` | `core::slice::get_unchecked` |
| 32 | `bitm-0.4.2/src/rank_select/select.rs:384`<br>`bitm-0.4.2/src/rank_select/select.rs:386` | `bitm-0.4.2/src/rank_select/select.rs:240`<br>`bitm-0.4.2/src/rank_select/select.rs:284` | `<rank_select::select::BinaryRankSearch as rank_select::select::Select0ForRank101111>::select0` | `core::slice::get_unchecked` |
| 33 | `bitm-0.4.2/src/rank_select/select.rs:641` | `bitm-0.4.2/src/rank_select/select.rs:582` | `<rank_select::select::CombinedSampling as rank_select::select::SelectForRank101111>::select` | `core::slice::get_unchecked` |
| 34 | `cyberex-0.3.12/src/void.rs:93` |  | `void::delete` | `std::boxed::Box::from_raw` |
| 36 | `cyberex-0.3.12/src/xffi/sto.rs:17` |  | `xffi::sto::cchar_to_string` | `std::ffi::CStr::from_ptr` |
| 37 | `cyberex-0.3.12/src/xffi/xtr.rs:10` |  | `xffi::xtr::string_to_buffer` | `std::ptr::copy_nonoverlapping` |
| 39 | `cyberex-0.3.12/src/xffi/xtr.rs:11` |  | `xffi::xtr::string_to_buffer` | `std::ptr::write_bytes` |
| 41 | `falcon_capstone-0.5.2/src/capstone.rs:394` |  | `capstone::InstrBuf::get` | `std::ptr::add` |
| 42 | `fast-able-1.11.17/src/vec.rs:184` |  | `vec::SyncVec::get_uncheck` | `core::slice::get_unchecked` |
| 43 | `fast-float-0.2.0/src/common.rs:78` |  | `common::AsciiStr::check_len` | `std::ptr::add` |
| 44 | `fast-float-0.2.0/src/common.rs:96` |  | `common::AsciiStr::read_u64` | `std::ptr::copy_nonoverlapping` |
| 45 | `fast-float-0.2.0/src/common.rs:23` |  | `common::AsciiStr::step_by` | `std::ptr::const_ptr::add` |
| 46 | `fast-float-0.2.0/src/common.rs:110` |  | `common::ByteSlice::get_at` | `core::slice::get_unchecked` |
| 47 | `fast-float-0.2.0/src/common.rs:165` |  | `common::ByteSlice::read_u64` | `std::ptr::copy_nonoverlapping` |
| 48 | `fast-float-0.2.0/src/common.rs:174` |  | `common::ByteSlice::write_u64` | `std::ptr::copy_nonoverlapping` |
| 49 | `file_mmap-0.20.0/src/lib.rs:85` |  | `FileMmap::write` | `std::ptr::offset` |
| 50 | `file_mmap-0.20.0/src/lib.rs:85` |  | `FileMmap::write` | `std::slice::from_raw_parts_mut` |
| 51 | `grubbnet-0.1.7/src/buffer.rs:24` |  | `buffer::NetworkBuffer::drain` | `std::ptr::copy` |
| 52 | `grubbnet-0.1.7/src/buffer.rs:25` |  | `buffer::NetworkBuffer::drain` | `std::ptr::offset` |
| 53 | `halo2curves-axiom-0.7.0/src/lib.rs:37` |  | `prefetch` | `std::ptr::add` |
| 54 | `hftbacktest-0.4.0/src/backtest/data/mod.rs:162` |  | `backtest::data::DataPtr::at` | `std::ptr::add` |
| 55 | `hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:381`<br>`hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:383` |  | `<depth::roivectormarketdepth::ROIVectorMarketDepth as depth::MarketDepth>::ask_qty_at_tick` | `core::slice::get_unchecked` |
| 56 | `hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:367`<br>`hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:369` |  | `<depth::roivectormarketdepth::ROIVectorMarketDepth as depth::MarketDepth>::bid_qty_at_tick` | `core::slice::get_unchecked` |
| 57 | `hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:264`<br>`hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:291` | `hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:35`<br>`hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:47` | `<depth::roivectormarketdepth::ROIVectorMarketDepth as depth::L2MarketDepth>::clear_depth` | `core::slice::get_unchecked` |
| 58 | `hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:260`<br>`hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:287` |  | `<depth::roivectormarketdepth::ROIVectorMarketDepth as depth::L2MarketDepth>::clear_depth` | `core::slice::get_unchecked_mut` |
| 59 | `hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:576`<br>`hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:622`<br>`hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:634`<br>`hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:680` |  | `<depth::roivectormarketdepth::ROIVectorMarketDepth as depth::L3MarketDepth>::modify_order` | `core::slice::get_unchecked_mut` |
| 60 | `hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:214` | `hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:47` | `<depth::roivectormarketdepth::ROIVectorMarketDepth as depth::L2MarketDepth>::update_ask_depth` | `core::slice::get_unchecked` |
| 61 | `hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:207` |  | `<depth::roivectormarketdepth::ROIVectorMarketDepth as depth::L2MarketDepth>::update_ask_depth` | `core::slice::get_unchecked_mut` |
| 62 | `hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:147` | `hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:35` | `<depth::roivectormarketdepth::ROIVectorMarketDepth as depth::L2MarketDepth>::update_bid_depth` | `core::slice::get_unchecked` |
| 63 | `hftbacktest-0.4.0/src/depth/roivectormarketdepth.rs:140` |  | `<depth::roivectormarketdepth::ROIVectorMarketDepth as depth::L2MarketDepth>::update_bid_depth` | `core::slice::get_unchecked_mut` |
| 64 | `hftbacktest-0.4.0/src/utils/aligned.rs:49` |  | `utils::aligned::AlignedArray::new` | `std::alloc::alloc` |
| 65 | `hftbacktest-0.4.0/src/utils/aligned.rs:48` |  | `utils::aligned::AlignedArray::new` | `std::alloc::Layout::from_size_align_unchecked` |
| 66 | `hugepage-rs-0.1.0/src/lib.rs:54` |  | `alloc` | `alloc::alloc::GlobalAlloc::alloc` |
| 67 | `hugepage-rs-0.1.0/src/boxed.rs:19` |  | `boxed::Box::new` | `std::ptr::NonNull::as_mut` |
| 68 | `hugepage-rs-0.1.0/src/lib.rs:70` |  | `dealloc` | `alloc::alloc::GlobalAlloc::dealloc` |
| 69 | `hugepage-rs-0.1.0/src/boxed.rs:18` |  | `boxed::Box::new` | `std::alloc::GlobalAlloc::alloc` |
| 70 | `i_tree-0.9.0/src/tree.rs:72` |  | `tree::Tree::mut_node` | `core::slice::get_unchecked_mut` |
| 71 | `i_tree-0.9.0/src/tree.rs:65` |  | `tree::Tree::node` | `core::slice::get_unchecked` |
| 72 | `i_triangle-0.26.0/src/delaunay/delaunay.rs:75`<br>`i_triangle-0.26.0/src/delaunay/delaunay.rs:84` |  | `delaunay::delaunay::Delaunay::build` | `core::slice::get_unchecked` |
| 73 | `i_triangle-0.26.0/src/delaunay/delaunay.rs:77` |  | `delaunay::delaunay::Delaunay::build` | `core::slice::get_unchecked_mut` |
| 74 | `i_triangle-0.26.0/src/delaunay/triangle.rs:13` |  | `delaunay::triangle::DTriangle::neighbor_by_order` | `core::slice::get_unchecked` |
| 75 | `i_triangle-0.26.0/src/delaunay/triangle.rs:19` |  | `delaunay::triangle::DTriangle::vertex_by_order` | `core::slice::get_unchecked` |
| 77 | `jh-0.1.0/src/compressor.rs:113`<br>`jh-0.1.0/src/compressor.rs:114`<br>`jh-0.1.0/src/compressor.rs:115`<br>`jh-0.1.0/src/compressor.rs:136`<br>`jh-0.1.0/src/compressor.rs:137`<br>`jh-0.1.0/src/compressor.rs:138` |  | `compressor::f8_impl` | `core::ptr::offset` |
| 78 | `jh-0.1.0/src/compressor.rs:112`<br>`jh-0.1.0/src/compressor.rs:113`<br>`jh-0.1.0/src/compressor.rs:114`<br>`jh-0.1.0/src/compressor.rs:115`<br>`jh-0.1.0/src/compressor.rs:135`<br>`jh-0.1.0/src/compressor.rs:136`<br>`jh-0.1.0/src/compressor.rs:137`<br>`jh-0.1.0/src/compressor.rs:138` |  | `compressor::f8_impl` | `core::ptr::read_unaligned` |
| 79 | `jomini-0.27.0/src/buffer.rs:45` |  | `buffer::BufferWindow::advance` | `std::ptr::add` |
| 81 | `jomini-0.27.0/src/buffer.rs:100`<br>`jomini-0.27.0/src/buffer.rs:106` |  | `buffer::BufferWindow::fill_buf` | `std::ptr::add` |
| 83 | `jomini-0.27.0/src/buffer.rs:75` |  | `buffer::BufferWindow::get` | `std::slice::from_raw_parts` |
| 84 | `jomini-0.27.0/src/buffer.rs:52` |  | `buffer::BufferWindow::window` | `std::slice::from_raw_parts` |
| 86 | `lurk-cli-0.3.8/src/arch/mod.rs:77` |  | `arch::read_string` | `std::ptr::offset` |
| 87 | `memmap-0.7.0/src/unix.rs:126` |  | `unix::MmapInner::flush` | `std::ptr::offset` |
| 88 | `memmap-0.7.0/src/unix.rs:140` |  | `unix::MmapInner::flush_async` | `std::ptr::mut_ptr::offset` |
| 89 | `memmap-0.7.0/src/unix.rs:70` | `memmap-0.7.0/src/unix.rs:62` | `unix::MmapInner::map` | `std::ptr::mut_ptr::offset` |
| 90 | `meshopt-0.3.0/src/optimize.rs:166` |  | `optimize::optimize_overdraw_in_place` | `std::ptr::add` |
| 91 | `meshopt-0.3.0/src/shadow.rs:12` |  | `shadow::generate_shadow_indices` | `std::ptr::add` |
| 92 | `meshopt-0.3.0/src/simplify.rs:39` |  | `simplify::simplify` | `std::ptr::add` |
| 93 | `meshopt-0.3.0/src/simplify.rs:198` |  | `simplify::simplify_sloppy` | `std::ptr::add` |
| 94 | `meshopt-0.3.0/src/simplify.rs:114` |  | `simplify::simplify_with_locks` | `std::ptr::add` |
| 95 | `meshopt-0.3.0/src/utilities.rs:188` |  | `utilities::VertexDataAdapter::pos_ptr` | `std::ptr::add` |
| 96 | `meshopt-0.3.0/src/utilities.rs:11` |  | `utilities::typed_to_bytes` | `std::slice::from_raw_parts` |
| 97 | `parsepatch-0.3.1/src/parser.rs:182` |  | `parser::LineReader::parse_numbers` | `core::slice::get_unchecked` |
| 98 | `ptr_hash-0.1.1/src/tiny_ef.rs:36` |  | `tiny_ef::TinyEf::index` | `core::slice::get_unchecked` |
| 99 | `ptr_hash-0.1.1/src/util.rs:11` |  | `util::prefetch_index` | `std::ptr::add` |
| 100 | `ptr_hash-0.1.1/src/pack.rs:72` | `ptr_hash-0.1.1/src/pack.rs:59` | `<[u16] as pack::Packed>::index` | `core::slice::get_unchecked` |
| 101 | `ptr_hash-0.1.1/src/pack.rs:73` | `ptr_hash-0.1.1/src/pack.rs:59` | `<[u32] as pack::Packed>::index` | `core::slice::get_unchecked` |
| 102 | `ptr_hash-0.1.1/src/pack.rs:74` | `ptr_hash-0.1.1/src/pack.rs:59` | `<[u64] as pack::Packed>::index` | `core::slice::get_unchecked` |
| 103 | `ptr_hash-0.1.1/src/pack.rs:71` | `ptr_hash-0.1.1/src/pack.rs:59` | `<[u8] as pack::Packed>::index` | `core::slice::get_unchecked` |
| 104 | `ptr_hash-0.1.1/src/bucket_idx.rs:40`<br>`ptr_hash-0.1.1/src/bucket_idx.rs:54` |  | `bucket_idx::index` | `core::slice::get_unchecked` |
| 105 | `ptr_hash-0.1.1/src/bucket_idx.rs:46` |  | `bucket_idx::index_mut` | `core::slice::get_unchecked_mut` |
| 106 | `ptr_hash-0.1.1/src/hash.rs:162` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::City128 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 107 | `ptr_hash-0.1.1/src/hash.rs:156` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::City64 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 108 | `ptr_hash-0.1.1/src/hash.rs:126` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::FastMurmur3_128 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 109 | `ptr_hash-0.1.1/src/hash.rs:149` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::Highway128 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 110 | `ptr_hash-0.1.1/src/hash.rs:142` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::Highway64 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 111 | `ptr_hash-0.1.1/src/hash.rs:197` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::Metro128 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 112 | `ptr_hash-0.1.1/src/hash.rs:188` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::Metro64 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 113 | `ptr_hash-0.1.1/src/hash.rs:120` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::Murmur2_64 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 114 | `ptr_hash-0.1.1/src/hash.rs:134` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::Murmur3_128 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 115 | `ptr_hash-0.1.1/src/hash.rs:216` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::Spooky128 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 116 | `ptr_hash-0.1.1/src/hash.rs:207` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::Spooky64 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 117 | `ptr_hash-0.1.1/src/hash.rs:168` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::Wy64 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 118 | `ptr_hash-0.1.1/src/hash.rs:180` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::Xx128 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 119 | `ptr_hash-0.1.1/src/hash.rs:174` | `ptr_hash-0.1.1/src/hash.rs:36` | `<hash::Xx64 as hash::Hasher>::hash` | `std::slice::from_raw_parts` |
| 120 | `ptr_hash-0.1.1/src/pack.rs:50`<br>`ptr_hash-0.1.1/src/pack.rs:51`<br>`ptr_hash-0.1.1/src/pack.rs:52`<br>`ptr_hash-0.1.1/src/pack.rs:53` | `ptr_hash-0.1.1/src/pack.rs:38` | `<std::vec::Vec as pack::Packed>::index` | `core::slice::get_unchecked` |
| 121 | `qwt-0.2.0/src/qvector/rs_qvector/rs_support_plain.rs:145`<br>`qwt-0.2.0/src/qvector/rs_qvector/rs_support_plain.rs:146` |  | `<qvector::rs_qvector::rs_support_plain::RSSupportPlain as qvector::rs_qvector::RSSupport>::rank_block` | `core::slice::get_unchecked` |
| 125 | `revm-interpreter-10.0.3/src/instructions/stack.rs:37` |  | `instructions::stack::push` | `std::ptr::add` |
| 126 | `revm-interpreter-10.0.3/src/instructions/stack.rs:32` |  | `instructions::stack::push` | `std::slice::from_raw_parts` |
| 133 | `revm-interpreter-10.0.3/src/interpreter/stack.rs:283` |  | `interpreter::stack::Stack::exchange` | `std::ptr::sub` |
| 134 | `revm-interpreter-10.0.3/src/interpreter/stack.rs:283` |  | `interpreter::stack::Stack::exchange` | `std::ptr::swap_nonoverlapping` |
| 138 | `revm-interpreter-10.0.3/src/interpreter/shared_memory.rs:159` | `revm-interpreter-10.0.3/src/macros.rs:6` | `interpreter::shared_memory::SharedMemory::slice_range` | `std::hint::unreachable_unchecked` |
| 139 | `revm-interpreter-10.0.3/src/interpreter/shared_memory.rs:174` | `revm-interpreter-10.0.3/src/macros.rs:6` | `interpreter::shared_memory::SharedMemory::slice_mut` | `std::hint::unreachable_unchecked` |
| 140 | `revm-interpreter-10.0.3/src/interpreter/stack.rs:204` | `revm-interpreter-10.0.3/src/macros.rs:6` | `interpreter::stack::Stack::push` | `std::hint::unreachable_unchecked` |
| 141 | `revm-interpreter-10.0.3/src/instructions/system.rs:35` | `revm-interpreter-10.0.3/src/macros.rs:6` | `instructions::system::codesize` | `std::hint::unreachable_unchecked` |
| 144 | `roqoqo-quest-0.14.4/src/quest_bindings.rs:267`<br>`roqoqo-quest-0.14.4/src/quest_bindings.rs:268`<br>`roqoqo-quest-0.14.4/src/quest_bindings.rs:270`<br>`roqoqo-quest-0.14.4/src/quest_bindings.rs:271` |  | `quest_bindings::ComplexMatrixN::set` | `std::ptr::add` |
| 145 | `roqoqo-quest-0.14.4/src/interface/pragma_operations.rs:303` | `roqoqo-quest-0.14.4/src/interface/pragma_operations.rs:615` | `interface::pragma_operations::execute_pragma_random_noise` | `std::slice::from_raw_parts_mut` |
| 146 | `rust-crypto-0.2.36/src/cryptoutil.rs:46` |  | `cryptoutil::write_u64v_le` | `core::slice::get_unchecked` |
| 147 | `rust-crypto-0.2.36/src/cryptoutil.rs:45` |  | `cryptoutil::write_u64v_le` | `core::slice::get_unchecked_mut` |
| 148 | `rust-crypto-0.2.36/src/cryptoutil.rs:83` |  | `cryptoutil::write_u32v_le` | `core::slice::get_unchecked` |
| 149 | `rust-crypto-0.2.36/src/cryptoutil.rs:82` |  | `cryptoutil::write_u32v_le` | `core::slice::get_unchecked_mut` |
| 150 | `rust-crypto-0.2.36/src/cryptoutil.rs:98` |  | `cryptoutil::read_u64v_be` | `core::slice::get_unchecked` |
| 151 | `rust-crypto-0.2.36/src/cryptoutil.rs:97` |  | `cryptoutil::read_u64v_be` | `core::slice::get_unchecked_mut` |
| 152 | `rust-crypto-0.2.36/src/cryptoutil.rs:100` |  | `cryptoutil::read_u64v_be` | `std::mem::uninitialized` |
| 153 | `rust-crypto-0.2.36/src/cryptoutil.rs:114` |  | `cryptoutil::read_u64v_le` | `core::slice::get_unchecked` |
| 154 | `rust-crypto-0.2.36/src/cryptoutil.rs:113` |  | `cryptoutil::read_u64v_le` | `core::slice::get_unchecked_mut` |
| 155 | `rust-crypto-0.2.36/src/cryptoutil.rs:116` |  | `cryptoutil::read_u64v_le` | `std::mem::uninitialized` |
| 156 | `rust-crypto-0.2.36/src/cryptoutil.rs:130` |  | `cryptoutil::read_u32v_be` | `core::slice::get_unchecked` |
| 157 | `rust-crypto-0.2.36/src/cryptoutil.rs:129` |  | `cryptoutil::read_u32v_be` | `core::slice::get_unchecked_mut` |
| 158 | `rust-crypto-0.2.36/src/cryptoutil.rs:132` |  | `cryptoutil::read_u32v_be` | `std::mem::uninitialized` |
| 159 | `rust-crypto-0.2.36/src/cryptoutil.rs:146` |  | `cryptoutil::read_u32v_le` | `core::slice::get_unchecked` |
| 160 | `rust-crypto-0.2.36/src/cryptoutil.rs:145` |  | `cryptoutil::read_u32v_le` | `core::slice::get_unchecked_mut` |
| 161 | `rust-crypto-0.2.36/src/cryptoutil.rs:148` |  | `cryptoutil::read_u32v_le` | `std::mem::uninitialized` |
| 162 | `rust-crypto-0.2.36/src/cryptoutil.rs:161` |  | `cryptoutil::read_u32_le` | `std::mem::uninitialized` |
| 163 | `rust-crypto-0.2.36/src/cryptoutil.rs:171` |  | `cryptoutil::read_u32_be` | `std::mem::uninitialized` |
| 164 | `rust-crypto-0.2.36/src/ghash.rs:166` |  | `ghash::Ghash::new` | `std::mem::uninitialized` |
| 165 | `rust-crypto-0.2.36/src/util.rs:50`<br>`rust-crypto-0.2.36/src/util.rs:51` |  | `util::fixed_time_eq` | `core::slice::get_unchecked` |
| 166 | `shaman-0.1.0/src/cryptoutil.rs:46` |  | `cryptoutil::write_u64v_le` | `core::slice::get_unchecked` |
| 167 | `shaman-0.1.0/src/cryptoutil.rs:45` |  | `cryptoutil::write_u64v_le` | `core::slice::get_unchecked_mut` |
| 168 | `shaman-0.1.0/src/cryptoutil.rs:83` |  | `cryptoutil::write_u32v_le` | `core::slice::get_unchecked` |
| 169 | `shaman-0.1.0/src/cryptoutil.rs:82` |  | `cryptoutil::write_u32v_le` | `core::slice::get_unchecked_mut` |
| 170 | `shaman-0.1.0/src/cryptoutil.rs:98` |  | `cryptoutil::read_u64v_be` | `core::slice::get_unchecked` |
| 171 | `shaman-0.1.0/src/cryptoutil.rs:97` |  | `cryptoutil::read_u64v_be` | `core::slice::get_unchecked_mut` |
| 172 | `shaman-0.1.0/src/cryptoutil.rs:100` |  | `cryptoutil::read_u64v_be` | `std::mem::uninitialized` |
| 173 | `shaman-0.1.0/src/cryptoutil.rs:114` |  | `cryptoutil::read_u64v_le` | `core::slice::get_unchecked` |
| 174 | `shaman-0.1.0/src/cryptoutil.rs:113` |  | `cryptoutil::read_u64v_le` | `core::slice::get_unchecked_mut` |
| 175 | `shaman-0.1.0/src/cryptoutil.rs:116` |  | `cryptoutil::read_u64v_le` | `std::mem::uninitialized` |
| 176 | `shaman-0.1.0/src/cryptoutil.rs:130` |  | `cryptoutil::read_u32v_be` | `core::slice::get_unchecked` |
| 177 | `shaman-0.1.0/src/cryptoutil.rs:129` |  | `cryptoutil::read_u32v_be` | `core::slice::get_unchecked_mut` |
| 178 | `shaman-0.1.0/src/cryptoutil.rs:132` |  | `cryptoutil::read_u32v_be` | `std::mem::uninitialized` |
| 179 | `shaman-0.1.0/src/cryptoutil.rs:146` |  | `cryptoutil::read_u32v_le` | `core::slice::get_unchecked` |
| 180 | `shaman-0.1.0/src/cryptoutil.rs:145` |  | `cryptoutil::read_u32v_le` | `core::slice::get_unchecked_mut` |
| 181 | `shaman-0.1.0/src/cryptoutil.rs:148` |  | `cryptoutil::read_u32v_le` | `std::mem::uninitialized` |
| 182 | `shaman-0.1.0/src/cryptoutil.rs:161` |  | `cryptoutil::read_u32_le` | `std::mem::uninitialized` |
| 183 | `shaman-0.1.0/src/cryptoutil.rs:171` |  | `cryptoutil::read_u32_be` | `std::mem::uninitialized` |
| 186 | `splay_tree-0.3.1/src/iter.rs:68` |  | `<&'a [tree_core::Node<K, V>] as iter::Nodes>::get_node` | `core::slice::get_unchecked` |
| 188 | `stackvector-1.1.1/src/lib.rs:461` |  | `StackVec::drain` | `std::slice::from_raw_parts_mut` |
| 189 | `stackvector-1.1.1/src/lib.rs:354` | `stackvector-1.1.1/src/lib.rs:360` | `StackVec::from_vec` | `std::mem::uninitialized` |
| 190 | `stackvector-1.1.1/src/lib.rs:753` |  | `StackVec::insert_from_slice` | `std::ptr::copy` |
| 191 | `stackvector-1.1.1/src/lib.rs:754` |  | `StackVec::insert_from_slice` | `std::ptr::copy_nonoverlapping` |
| 192 | `stackvector-1.1.1/src/lib.rs:593` |  | `StackVec::insert_many` | `std::ptr::add` |
| 193 | `stackvector-1.1.1/src/lib.rs:596` |  | `StackVec::insert_many` | `std::ptr::copy` |
| 194 | `stackvector-1.1.1/src/lib.rs:649` |  | `StackVec::into_inner` | `std::ptr::read` |
| 195 | `stackvector-1.1.1/src/lib.rs:488` |  | `StackVec::pop` | `std::ptr::read` |
| 196 | `stackvector-1.1.1/src/lib.rs:551` |  | `StackVec::remove` | `std::ptr::copy` |
| 197 | `stackvector-1.1.1/src/lib.rs:551` |  | `StackVec::remove` | `std::ptr::offset` |
| 198 | `stackvector-1.1.1/src/lib.rs:550` |  | `StackVec::remove` | `std::ptr::read` |
| 199 | `stackvector-1.1.1/src/lib.rs:502` |  | `StackVec::truncate` | `std::ptr::drop_in_place` |
| 200 | `stackvector-1.1.1/src/lib.rs:817` |  | `<StackVec<A> as std::ops::Deref>::deref` | `std::slice::from_raw_parts` |
| 201 | `stackvector-1.1.1/src/lib.rs:827` |  | `<StackVec<A> as std::ops::DerefMut>::deref_mut` | `std::slice::from_raw_parts_mut` |
| 202 | `stackvector-1.1.1/src/lib.rs:994` |  | `<StackVec<A> as std::ops::Drop>::drop` | `std::ptr::drop_in_place` |
| 203 | `talc-5.0.3/src/base/bitfield.rs:109` |  | `<[B; N] as base::bitfield::BitField>::bit_scan_after` | `core::slice::<impl [T]>::get_unchecked` |
| 204 | `talc-5.0.3/src/base/bitfield.rs:134` |  | `<[B; N] as base::bitfield::BitField>::set_bit` | `core::slice::<impl [T]>::get_unchecked_mut` |
| 205 | `talc-5.0.3/src/base/bitfield.rs:143` |  | `<[B; N] as base::bitfield::BitField>::clear_bit` | `core::slice::<impl [T]>::get_unchecked_mut` |
| 206 | `talc-5.0.3/src/base/bitfield.rs:151` |  | `<[B; N] as base::bitfield::BitField>::read_bit` | `core::slice::<impl [T]>::get_unchecked` |
| 207 | `talc-5.0.3/src/base/bitfield.rs:213` |  | `<base::bitfield::TwoLevelBitField<L1B, L2B, L1LEN> as base::bitfield::BitField>::bit_scan_after` | `core::slice::<impl [T]>::get_unchecked` |
| 208 | `talc-5.0.3/src/base/bitfield.rs:239` |  | `<base::bitfield::TwoLevelBitField<L1B, L2B, L1LEN> as base::bitfield::BitField>::set_bit` | `core::slice::<impl [T]>::get_unchecked_mut` |
| 209 | `talc-5.0.3/src/base/bitfield.rs:248` |  | `<base::bitfield::TwoLevelBitField<L1B, L2B, L1LEN> as base::bitfield::BitField>::clear_bit` | `core::slice::<impl [T]>::get_unchecked_mut` |
| 210 | `talc-5.0.3/src/base/bitfield.rs:250` |  | `<base::bitfield::TwoLevelBitField<L1B, L2B, L1LEN> as base::bitfield::BitField>::clear_bit` | `core::slice::<impl [T]>::get_unchecked` |
| 211 | `talc-5.0.3/src/base/bitfield.rs:260` |  | `<base::bitfield::TwoLevelBitField<L1B, L2B, L1LEN> as base::bitfield::BitField>::read_bit` | `core::slice::<impl [T]>::get_unchecked` |
| 212 | `talc-5.0.3/src/source/allocator.rs:97` |  | `<source::allocator::AllocatorSource<A> as source::Source>::acquire` | `core::alloc::Layout::from_size_align_unchecked` |
| 213 | `talc-5.0.3/src/source/global_alloc.rs:93` |  | `<source::global_alloc::GlobalAllocSource<G> as source::Source>::acquire` | `core::alloc::Layout::from_size_align_unchecked` |
| 215 | `talc-5.0.3/src/source/global_alloc.rs:94` |  | `<source::global_alloc::GlobalAllocSource<G> as source::Source>::acquire` | `core::alloc::GlobalAlloc::alloc` |

## List1 rows outside the 188 RuKLEE matches

The 27 rows below complete the 215-row reference list. The first column is the data-row number in [the spreadsheet’s reference list](https://docs.google.com/spreadsheets/d/1R66-C7AFCoK7d3IbhbMm297010pAjeG7TAM-0EKW4iQ/edit?gid=1239422964#gid=1239422964), excluding the header. Rows 26 and 27 were excluded by the original matching rule because the reference uses a macro caller and the reported violations name expanded methods. The rule can include macro-expanded findings when the recorded caller matches the reference. The reference list gives row 26 the crate value `b`. Its issue link and the original comparison note identify it as `azul-css-0.0.8`.

The evidence column distinguishes the documented exclusions from observations in the [archived full matrices](../../eval/ruklee-full/). For crates that used a separate list1-specific run, the archived full matrix provides context and can report a different outcome. An absent pair or an inconclusive status leaves the reason for exclusion open. Safe4U hits use its [published TP table](safe4u-tp.md).

| Row | Crate | Reference caller | Unsafe API | RuKLEE evidence | Safe4U hit |
|---:|---|---|---|---|:---:|
| 26 | `azul-css-0.0.8` | `macros::impl_vec_mut!::as_mut` | `std::slice::from_raw_parts_mut` | Macro caller mismatch. The original comparison records a finding under expanded vector methods. | No |
| 27 | `azul-css-0.0.8` | `macros::impl_vec_mut!::try_reserve` | `std::alloc::realloc` | Macro caller mismatch. The original comparison records a finding under expanded vector methods. | No |
| 35 | `cyberex-0.3.12` | `void::opacue_to_ref` | `core::raw pointer dereference` | No matching raw-dereference pair located in the archived full matrix. | No |
| 38 | `cyberex-0.3.12` | `xffi::xtr::string_to_buffer` | `std::ptr::add` | Archived full matrix records `reached-timeout` at `src/xffi/xtr.rs:11`. | Yes |
| 40 | `cyberex-0.3.12` | `xffi::xtr::string_to_dbuffer` | `core::raw pointer dereference` | No matching raw-dereference pair located in the archived full matrix. | No |
| 76 | `i_triangle-0.26.0` | `monotone::mslice_buffer::MSliceBuffer::new` | `core::slice::get_unchecked_mut` | Archived full matrix records `low-confidence-sat` at lines 44–45 and `verified` at line 48. | Yes |
| 80 | `jomini-0.27.0` | `buffer::BufferWindow::consumed_data` | `std::ptr::offset_from` | Archived full matrix records `reached` at `src/buffer.rs:67`. | No |
| 82 | `jomini-0.27.0` | `buffer::BufferWindow::get` | `std::ptr::offset_from` | Archived full matrix records `reached` at `src/buffer.rs:74`. | Yes |
| 85 | `jomini-0.27.0` | `buffer::BufferWindow::window_len` | `std::ptr::offset_from` | Archived full matrix records `reached` at `src/buffer.rs:57`. | No |
| 122 | `revm-interpreter-10.0.3` | `instructions::control::rjump` | `std::ptr::offset` | Run discrepancy. The archived full matrix records a violation at `src/instructions/control.rs:14`. The documented comparison used a separate list1-specific run, whose artifacts are unavailable in this checkout. | Yes |
| 123 | `revm-interpreter-10.0.3` | `instructions::control::rjumpi` | `std::ptr::offset` | Archived full matrix records `klee-error` at `src/instructions/control.rs:28`. | Yes |
| 124 | `revm-interpreter-10.0.3` | `instructions::control::rjumpv` | `std::ptr::offset` | Archived full matrix records `klee-error` at lines 45, 48, and 53. | Yes |
| 127 | `revm-interpreter-10.0.3` | `interpreter::Interpreter::current_opcode` | `core::raw pointer dereference` | No matching raw-dereference pair located in the archived full matrix. | No |
| 128 | `revm-interpreter-10.0.3` | `interpreter::Interpreter::load_eof_code` | `std::ptr::add` | Archived full matrix records `low-confidence-sat` at `src/interpreter.rs:135`. | Yes |
| 129 | `revm-interpreter-10.0.3` | `interpreter::Interpreter::program_counter` | `std::ptr::offset_from` | Archived full matrix records `reached` at `src/interpreter.rs:343`. | Yes |
| 130 | `revm-interpreter-10.0.3` | `interpreter::Interpreter::step` | `core::raw pointer dereference` | No matching raw-dereference pair located in the archived full matrix. | No |
| 131 | `revm-interpreter-10.0.3` | `interpreter::stack::Stack::dup` | `std::ptr::copy_nonoverlapping` | Archived full matrix records `verified` at `src/interpreter/stack.rs:242`. | No |
| 132 | `revm-interpreter-10.0.3` | `interpreter::stack::Stack::dup` | `alloc::vec::Vec::set_len` | No matching caller and `set_len` pair located in the archived full matrix. | No |
| 135 | `revm-interpreter-10.0.3` | `interpreter::stack::Stack::push_slice` | `alloc::vec::Vec::set_len` | No matching caller and `set_len` pair located in the archived full matrix. | No |
| 136 | `revm-interpreter-10.0.3` | `interpreter::stack::Stack::push_slice` | `std::ptr::write` | Archived full matrix records `verified` at lines 316, 329, and 337. | No |
| 137 | `revm-interpreter-10.0.3` | `interpreter::stack::Stack::push_slice` | `std::ptr::write_bytes` | Archived full matrix records `verified` at `src/interpreter/stack.rs:346`. | No |
| 142 | `revm-interpreter-10.0.3` | `instructions::system::codecopy` | `std::hint::unreachable_unchecked` | Archived full matrix records `low-confidence-sat` at `src/instructions/system.rs:51`. | No |
| 143 | `roqoqo-quest-0.14.4` | `quest_bindings::ComplexMatrixN::set` | `core::raw pointer dereference` | No matching raw-dereference pair located in the archived full matrix. | No |
| 184 | `splay_tree-0.3.1` | `tree_core::Tree::node_mut` | `core::slice::get_unchecked_mut` | Caller spelling discrepancy. The archived violation at `src/tree_core.rs:425` uses `Tree::<K, V>::node_mut`. The reason for exclusion from the 188 local matches has not been established. | Yes |
| 185 | `splay_tree-0.3.1` | `tree_core::Tree::node_ref` | `core::slice::get_unchecked` | Caller spelling discrepancy. The archived violation at `src/tree_core.rs:422` uses `Tree::<K, V>::node_ref`. The reason for exclusion from the 188 local matches has not been established. | Yes |
| 187 | `splay_tree-0.3.1` | `<&'a [tree_core::Node<K, V>] as iter::Nodes>::get_node` | `core::slice::get_unchecked_mut` | Impl receiver mismatch. The reference names the shared-slice impl. The archived violation at `src/iter.rs:77` names the mutable-slice impl. | No |
| 214 | `talc-5.0.3` | `<source::global_alloc::GlobalAllocSource<G> as core::ops::Drop>::drop` | `core::alloc::GlobalAlloc::dealloc` | Archived full matrix records `low-confidence-sat` and `eval-error` at `src/source/global_alloc.rs:168`. | No |
