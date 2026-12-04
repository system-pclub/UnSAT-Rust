#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-mod-rs-216-40-step2-core-rule-855-b5906cdb68")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_mod_rs_216_40_step2_core_rule_855_b5906cdb68() {
    let mut __unsat_rerun_sym_000 = 5764607523034234880usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let content: Box<[u64]> = vec![0u64; 8].into_boxed_slice();
    let l1ranks: Box<[usize]> = vec![0usize; 1].into_boxed_slice();
    let l2ranks: Box<[u64]> = vec![0u64; 1].into_boxed_slice();

    let rs = crate::rank_select::RankSelect101111::<
        crate::rank_select::select::BinaryRankSearch,
        crate::rank_select::select::BinaryRankSearch,
        Box<[u64]>,
    > {
        content,
        l1ranks,
        l2ranks,
        select: crate::rank_select::select::BinaryRankSearch,
        select0: crate::rank_select::select::BinaryRankSearch,
    };

    let _ = <crate::rank_select::RankSelect101111<
        crate::rank_select::select::BinaryRankSearch,
        crate::rank_select::select::BinaryRankSearch,
        Box<[u64]>,
    > as crate::rank_select::Rank>::try_rank(&rs, __unsat_rerun_sym_000);
}

