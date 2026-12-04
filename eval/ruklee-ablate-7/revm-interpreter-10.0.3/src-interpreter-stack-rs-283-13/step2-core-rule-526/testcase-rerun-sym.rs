#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-283-13-step2-core-rule-526-679f7dfacb")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_283_13_step2_core_rule_526_679f7dfacb() {
    let mut __unsat_rerun_sym_000 = 1024;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1010;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 4611686018427387904usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut stack = crate::Stack::new();

    let mut backing = Vec::with_capacity(__unsat_rerun_sym_000);
    backing.resize(__unsat_rerun_sym_001, crate::primitives::U256::from(__unsat_rerun_sym_002));

    *stack.data_mut() = backing;

    let _ = stack.exchange(__unsat_rerun_sym_003, __unsat_rerun_sym_004);
}

