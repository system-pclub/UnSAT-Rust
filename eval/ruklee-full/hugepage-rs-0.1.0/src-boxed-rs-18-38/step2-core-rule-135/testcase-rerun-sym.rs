#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-boxed-rs-18-38-step2-core-rule-135-cdb296d907")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_boxed_rs_18_38_step2_core_rule_135_cdb296d907() {
    let mut __unsat_rerun_sym_000 = 0u16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let _ = crate::boxed::Box::new((__unsat_rerun_sym_000, __unsat_rerun_sym_001));
}

