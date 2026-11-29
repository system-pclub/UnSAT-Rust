#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-283-44-step2-core-rule-621-f4dc0c6d54")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_283_44_step2_core_rule_621_f4dc0c6d54() {
    let mut __unsat_rerun_sym_000 = 1u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 255;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut stack = crate::Stack::new();
    *stack.data_mut() = vec![crate::primitives::U256::from(__unsat_rerun_sym_000)];

    let _ = stack.exchange(__unsat_rerun_sym_001, usize::MAX - __unsat_rerun_sym_002);
}

