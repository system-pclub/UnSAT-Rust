#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-270-9-step2-core-rule-232-f0aa05dc5e")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_270_9_step2_supplement_16_f0aa05dc5e() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut stack = crate::Stack::new();

    let data = stack.data_mut();
    data.clear();

    let _ = stack.exchange(__unsat_rerun_sym_000, __unsat_rerun_sym_001);
}

