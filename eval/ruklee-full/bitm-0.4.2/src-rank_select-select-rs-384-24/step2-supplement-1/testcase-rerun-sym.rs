#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-select-rs-384-24-step2-supplement-1-593ed6ed40")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_select_rs_384_24_step2_supplement_1_593ed6ed40() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use crate::{BinaryRankSearch, Select0ForRank101111};

    let content: Box<[u64]> = vec![0u64; 1].into_boxed_slice();
    let l1ranks: Box<[usize]> = vec![0usize].into_boxed_slice();
    let l2ranks: Box<[u64]> = vec![0xDEAD_BEEF_DEAD_BEEFu64, 0x0123_4567_89AB_CDEFu64].into_boxed_slice();

    let sel = BinaryRankSearch;
    let _ = <BinaryRankSearch as Select0ForRank101111>::select0(
        &sel,
        &content,
        &l1ranks,
        &l2ranks,
        __unsat_rerun_sym_000,
    );
}

