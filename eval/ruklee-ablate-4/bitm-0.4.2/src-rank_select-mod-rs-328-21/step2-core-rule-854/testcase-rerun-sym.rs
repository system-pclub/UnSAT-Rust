#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-rank-select-mod-rs-328-21-step2-core-rule-854-f05146d06e")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_rank_select_mod_rs_328_21_step2_supplement_1_f05146d06e() {
    let mut __unsat_rerun_sym_000 = 563920942359642112usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let rs = crate::RankSimple {
        content: vec![0u64].into_boxed_slice(),
        ranks: Box::<[u32]>::default(),
    };

    let _ = crate::rank_select::RankSimple::try_rank(&rs, __unsat_rerun_sym_000);
}

