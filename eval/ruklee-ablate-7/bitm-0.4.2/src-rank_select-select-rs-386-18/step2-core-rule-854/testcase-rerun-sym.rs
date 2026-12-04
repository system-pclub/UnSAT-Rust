#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-select-rs-386-18-step2-core-rule-854-3488a36e0b")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_select_rs_386_18_step2_core_rule_854_3488a36e0b() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use crate::{BinaryRankSearch, Select0ForRank101111};

    let select = BinaryRankSearch;

    let content: Box<[u64]> = vec![0u64].into_boxed_slice();
    let l1ranks: Box<[usize]> = vec![0usize].into_boxed_slice();
    let l2ranks: Box<[u64]> = vec![0u64].into_boxed_slice();

    let rank = usize::MAX - __unsat_rerun_sym_000;

    let _ = <BinaryRankSearch as Select0ForRank101111>::select0(
        &select,
        &content,
        &l1ranks,
        &l2ranks,
        rank,
    );
}

