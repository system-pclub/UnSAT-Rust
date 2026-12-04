#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-select-rs-386-18-step2-core-rule-854-b6f74b1314")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_select_rs_386_18_step2_supplement_1_b6f74b1314() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use crate::{BinaryRankSearch, Select0ForRank101111};

    let select = BinaryRankSearch;

    let content: Box<[u64]> = Box::new([]);
    let l1ranks: Box<[usize]> = Box::new([0]);
    let l2ranks: Box<[u64]> = Box::new([0]);

    let _ = <BinaryRankSearch as Select0ForRank101111>::select0(
        &select,
        &content,
        &l1ranks,
        &l2ranks,
        usize::MAX - __unsat_rerun_sym_000,
    );
}

