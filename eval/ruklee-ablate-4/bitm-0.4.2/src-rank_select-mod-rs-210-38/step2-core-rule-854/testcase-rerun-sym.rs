#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-mod-rs-210-38-step2-core-rule-854-071fd707cc")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_mod_rs_210_38_step2_supplement_1_071fd707cc() {
    let mut __unsat_rerun_sym_000 = 18374686479671623680usize;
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

    let rs = crate::RankSelect101111::<crate::BinaryRankSearch, crate::BinaryRankSearch, BV> {
        content: BV {
            data: vec![0u64; 1].into_boxed_slice(),
        },
        l1ranks: vec![0usize; 1].into_boxed_slice(),
        l2ranks: Vec::<u64>::new().into_boxed_slice(),
        select: crate::BinaryRankSearch,
        select0: crate::BinaryRankSearch,
    };

    let _ = <crate::RankSelect101111<crate::BinaryRankSearch, crate::BinaryRankSearch, BV> as crate::Rank>::try_rank(
        &rs,
        __unsat_rerun_sym_000,
    );
}

