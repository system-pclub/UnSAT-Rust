#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-mod-rs-216-40-step2-supplement-2-763a16a572")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_mod_rs_216_40_step2_supplement_2_763a16a572() {
    let mut __unsat_rerun_sym_000 = 64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use crate::{Rank, RankSelect101111};

    let content: Box<[u64]> = vec![0x6A_21_55_79_10_90_32_F3u64; 1].into_boxed_slice();

    let mut rs: RankSelect101111 = content.into();

    rs.l1ranks = vec![0usize; 1].into_boxed_slice();
    rs.l2ranks = vec![0u64; 1].into_boxed_slice();

    let _ = <RankSelect101111 as Rank>::try_rank(&rs, __unsat_rerun_sym_000);
}

