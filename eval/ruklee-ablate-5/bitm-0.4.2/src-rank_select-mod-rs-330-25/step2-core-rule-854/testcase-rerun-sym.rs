#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-mod-rs-330-25-step2-core-rule-854-d48e17901b")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_mod_rs_330_25_step2_supplement_1_d48e17901b() {
    let mut __unsat_rerun_sym_000 = 64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let content = vec![0u64; 1].into_boxed_slice();
    let ranks = vec![0u32; 1].into_boxed_slice();

    let receiver = crate::rank_select::RankSimple { content, ranks };

    let _ = crate::rank_select::RankSimple::try_rank(&receiver, __unsat_rerun_sym_000);
}

