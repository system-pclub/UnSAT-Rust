#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-select-rs-361-24-step2-core-rule-854-1698fd481a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_select_rs_361_24_step2_core_rule_854_1698fd481a() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    use crate::rank_select::select::{BinaryRankSearch, SelectForRank101111};

    let sel = BinaryRankSearch;

    let content: [u64; 0] = [];
    let l1ranks: [usize; 2] = [__unsat_rerun_sym_000, __unsat_rerun_sym_001];
    let l2ranks: [u64; 1] = [__unsat_rerun_sym_002];
    let rank: usize = __unsat_rerun_sym_003;

    let _ = <BinaryRankSearch as SelectForRank101111>::select(
        &sel,
        &content,
        &l1ranks,
        &l2ranks,
        rank,
    );
}

