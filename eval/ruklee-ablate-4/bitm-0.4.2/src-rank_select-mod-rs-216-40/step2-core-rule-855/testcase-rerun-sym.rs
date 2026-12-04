#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-mod-rs-216-40-step2-core-rule-855-763a16a572")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_mod_rs_216_40_step2_supplement_2_763a16a572() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use std::ops::Deref;

    struct OneWordBV([u64; 1]);
    impl Deref for OneWordBV {
        type Target = [u64];
        fn deref(&self) -> &[u64] {
            &self.0
        }
    }

    let bv = OneWordBV([0xFFFF_FFFF_FFFF_FFFF]);
    let mut rs = crate::rank_select::RankSelect101111::<
        crate::rank_select::BinaryRankSearch,
        crate::rank_select::BinaryRankSearch,
        _,
    >::from(bv);

    rs.l1ranks = vec![0usize; 1].into_boxed_slice();
    rs.l2ranks = vec![0u64; 1].into_boxed_slice();

    let _ = <crate::rank_select::RankSelect101111<
        crate::rank_select::BinaryRankSearch,
        crate::rank_select::BinaryRankSearch,
        _,
    > as crate::rank_select::Rank>::try_rank(&rs, __unsat_rerun_sym_000);
}

