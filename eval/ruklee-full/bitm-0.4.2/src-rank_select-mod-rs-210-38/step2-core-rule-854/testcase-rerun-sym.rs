#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-mod-rs-210-38-step2-core-rule-854-071fd707cc")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_mod_rs_210_38_step2_supplement_1_071fd707cc() {
    let mut __unsat_rerun_sym_000 = 15852670688344145920usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use std::ops::Deref;

    struct BV {
        data: Box<[u64]>,
    }

    impl Deref for BV {
        type Target = [u64];
        fn deref(&self) -> &[u64] {
            &self.data
        }
    }

    let content = BV {
        data: vec![0u64; 1].into_boxed_slice(),
    };

    let rs = crate::rank_select::RankSelect101111::<
        crate::rank_select::BinaryRankSearch,
        crate::rank_select::BinaryRankSearch,
        BV,
    > {
        content,
        l1ranks: Box::new([0usize]),
        l2ranks: Box::new([]),
        select: crate::rank_select::BinaryRankSearch,
        select0: crate::rank_select::BinaryRankSearch,
    };

    let _ = <crate::rank_select::RankSelect101111<
        crate::rank_select::BinaryRankSearch,
        crate::rank_select::BinaryRankSearch,
        BV,
    > as crate::rank_select::Rank>::try_rank(&rs, __unsat_rerun_sym_000);
}

