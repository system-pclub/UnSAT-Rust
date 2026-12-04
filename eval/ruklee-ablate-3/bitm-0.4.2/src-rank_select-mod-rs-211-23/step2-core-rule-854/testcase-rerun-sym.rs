#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-mod-rs-211-23-step2-core-rule-854-329f8a075c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_mod_rs_211_23_step2_core_rule_854_329f8a075c() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 12172967520381052864usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use std::ops::Deref;

    struct BV {
        data: &'static [u64],
    }

    impl Deref for BV {
        type Target = [u64];
        fn deref(&self) -> &[u64] {
            self.data
        }
    }

    let content: &'static [u64] = &*Box::leak(Box::new([__unsat_rerun_sym_000]));
    let l1ranks: Box<[usize]> = Box::new([]);
    let l2ranks: Box<[u64]> = Box::new([0]);

    let rs = crate::rank_select::RankSelect101111 {
        content: BV { data: content },
        l1ranks,
        l2ranks,
        select: crate::rank_select::BinaryRankSearch,
        select0: crate::rank_select::BinaryRankSearch,
    };

    let _ = <crate::rank_select::RankSelect101111<
        crate::rank_select::BinaryRankSearch,
        crate::rank_select::BinaryRankSearch,
        BV,
    > as crate::rank_select::Rank>::try_rank(&rs, __unsat_rerun_sym_001);
}

