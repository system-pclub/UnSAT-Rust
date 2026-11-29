#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-select-rs-361-24-step2-supplement-1-9e391d2be9")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_select_rs_361_24_step2_supplement_1_9e391d2be9() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let content: Box<[u64]> = vec![0xFFFF_FFFF_FFFF_FFFFu64].into_boxed_slice();
    let l1ranks: Box<[usize]> = vec![0usize, 1usize].into_boxed_slice();
    let l2ranks: Box<[u64]> = vec![0u64].into_boxed_slice();

    let sel = <crate::BinaryRankSearch as crate::SelectForRank101111>::new(
        &content,
        &l1ranks,
        &l2ranks,
        __unsat_rerun_sym_000,
    );

    let _ = <crate::BinaryRankSearch as crate::SelectForRank101111>::select(
        &sel,
        &content,
        &l1ranks,
        &l2ranks,
        __unsat_rerun_sym_001,
    );
}

