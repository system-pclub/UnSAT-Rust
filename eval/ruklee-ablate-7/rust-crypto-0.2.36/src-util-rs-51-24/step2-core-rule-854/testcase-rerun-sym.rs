#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-util-rs-51-24-step2-core-rule-854-313bdb9c88")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_util_rs_51_24_step2_core_rule_854_313bdb9c88() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let lhs = [__unsat_rerun_sym_000; 1];
    let rhs: [u8; 0] = [];
    let _ = crate::util::fixed_time_eq(&lhs, &rhs);
}

