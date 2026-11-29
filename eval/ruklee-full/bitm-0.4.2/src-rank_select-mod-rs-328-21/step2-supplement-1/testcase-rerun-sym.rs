#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-mod-rs-328-21-step2-supplement-1-f05146d06e")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_mod_rs_328_21_step2_supplement_1_f05146d06e() {
    let mut __unsat_rerun_sym_000 = 12352445480816441536usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let content: Box<[u64]> = vec![0u64; 8].into_boxed_slice();
    let ranks: Box<[u32]> = Vec::<u32>::new().into_boxed_slice();
    let rs = crate::RankSimple { content, ranks };
    let _ = crate::RankSimple::try_rank(&rs, __unsat_rerun_sym_000);
}

