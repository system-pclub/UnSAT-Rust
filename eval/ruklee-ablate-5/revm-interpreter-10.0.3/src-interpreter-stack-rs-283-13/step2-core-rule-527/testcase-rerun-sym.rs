#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-283-13-step2-core-rule-527-c0baf03b2e")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_283_13_step2_core_rule_520_c0baf03b2e() {
    let mut __unsat_rerun_sym_000 = 0x1111u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0x2222u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0x3333u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut stack = crate::Stack::new();

    let mut backing = vec![
        crate::primitives::U256::from(__unsat_rerun_sym_000),
        crate::primitives::U256::from(__unsat_rerun_sym_001),
        crate::primitives::U256::from(__unsat_rerun_sym_002),
    ];
    *stack.data_mut() = backing;

    let _ = stack.exchange(__unsat_rerun_sym_003, __unsat_rerun_sym_004);
}

