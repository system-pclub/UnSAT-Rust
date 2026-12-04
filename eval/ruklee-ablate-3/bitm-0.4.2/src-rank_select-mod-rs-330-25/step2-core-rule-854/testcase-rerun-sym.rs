#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-mod-rs-330-25-step2-core-rule-854-e4de90e89f")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_mod_rs_330_25_step2_core_rule_854_e4de90e89f() {
    let mut __unsat_rerun_sym_000 = 576;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let content: Box<[u64]> = vec![0u64; 9].into_boxed_slice();
    let ranks: Box<[u32]> = vec![0u32; 1].into_boxed_slice();

    let receiver = crate::RankSimple { content, ranks };

    let _ = crate::RankSimple::try_rank(&receiver, __unsat_rerun_sym_000);
}

