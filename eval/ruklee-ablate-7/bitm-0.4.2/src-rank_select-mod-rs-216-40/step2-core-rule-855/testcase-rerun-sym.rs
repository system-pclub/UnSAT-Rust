#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-mod-rs-216-40-step2-core-rule-855-b5906cdb68")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_mod_rs_216_40_step2_core_rule_855_b5906cdb68() {
    let mut __unsat_rerun_sym_000 = 64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use crate::{Rank, RankSelect101111};

    let content: Box<[u64]> = vec![0u64; 1].into_boxed_slice();
    let l1ranks: Box<[usize]> = vec![0usize].into_boxed_slice();
    let l2ranks: Box<[u64]> = vec![0u64].into_boxed_slice();

    let rs = RankSelect101111 {
        content,
        l1ranks,
        l2ranks,
        select: crate::BinaryRankSearch,
        select0: crate::BinaryRankSearch,
    };

    let _ = <RankSelect101111<crate::BinaryRankSearch, crate::BinaryRankSearch, Box<[u64]>> as Rank>::try_rank(
        &rs,
        __unsat_rerun_sym_000,
    );
}

