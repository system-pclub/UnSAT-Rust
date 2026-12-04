#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-mod-rs-216-40-step2-core-rule-855-b5906cdb68")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_mod_rs_216_40_step2_core_rule_855_b5906cdb68() {
    let mut __unsat_rerun_sym_000 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    use std::cell::Cell;
    use std::ops::Deref;

    struct BV {
        data: Vec<u64>,
    }

    impl Deref for BV {
        type Target = [u64];
        fn deref(&self) -> &[u64] {
            &self.data
        }
    }

    let content = BV {
        data: vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001],
    };

    let rs = crate::rank_select::RankSelect101111 {
        content,
        l1ranks: vec![0usize; 1].into_boxed_slice(),
        l2ranks: vec![0u64; 1].into_boxed_slice(),
        select: crate::rank_select::BinaryRankSearch,
        select0: crate::rank_select::BinaryRankSearch,
    };

    let index = Cell::new(__unsat_rerun_sym_002);
    let _ = <crate::rank_select::RankSelect101111<
        crate::rank_select::BinaryRankSearch,
        crate::rank_select::BinaryRankSearch,
        BV,
    > as crate::rank_select::Rank>::try_rank(&rs, index.get());
}

