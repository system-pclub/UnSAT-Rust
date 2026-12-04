#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-select-rs-366-18-step2-core-rule-854-782037060f")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_select_rs_366_18_step2_core_rule_854_782037060f() {
    let mut __unsat_rerun_sym_000 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0x0123_4567_89AB_CDEFu64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    use crate::rank_select::{BinaryRankSearch, SelectForRank101111};

    let sel = BinaryRankSearch;

    let content: Box<[u64]> = vec![__unsat_rerun_sym_000].into_boxed_slice();
    let l1ranks: Box<[usize]> = vec![__unsat_rerun_sym_001].into_boxed_slice();
    let l2ranks: Box<[u64]> = vec![__unsat_rerun_sym_002].into_boxed_slice();

    let _ = <BinaryRankSearch as SelectForRank101111>::select(
        &sel,
        &content,
        &l1ranks,
        &l2ranks,
        usize::MAX,
    );
}

