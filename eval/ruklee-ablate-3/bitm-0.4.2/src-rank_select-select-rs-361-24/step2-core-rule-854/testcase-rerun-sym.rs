#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-select-rs-361-24-step2-core-rule-854-1698fd481a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_select_rs_361_24_step2_core_rule_854_1698fd481a() {
    let mut __unsat_rerun_sym_000 = 0usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use crate::{BinaryRankSearch, SelectForRank101111};

    let self_obj = BinaryRankSearch;

    let content: Box<[u64]> = vec![0xFFFF_FFFF_FFFF_FFFFu64].into_boxed_slice();

    let l1ranks: Box<[usize]> = vec![0usize, 2usize].into_boxed_slice();

    let l2ranks: Box<[u64]> = vec![0u64].into_boxed_slice();

    let rank = __unsat_rerun_sym_000;

    let _ = <BinaryRankSearch as SelectForRank101111>::select(
        &self_obj,
        &content,
        &l1ranks,
        &l2ranks,
        rank,
    );
}

