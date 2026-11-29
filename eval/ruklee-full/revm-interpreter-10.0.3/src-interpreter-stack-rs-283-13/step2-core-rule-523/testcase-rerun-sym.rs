#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-283-13-step2-core-rule-523-af61e338cf")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_283_13_step2_core_rule_523_af61e338cf() {
    let mut __unsat_rerun_sym_000 = 641;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 229;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 2u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 3u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 18302628903300100612usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut stack = crate::Stack::new();

    let mut backing = Vec::with_capacity(__unsat_rerun_sym_000);
    backing.resize(__unsat_rerun_sym_001, crate::primitives::U256::from(__unsat_rerun_sym_002));
    backing[0] = crate::primitives::U256::from(__unsat_rerun_sym_003);
    backing[1] = crate::primitives::U256::from(__unsat_rerun_sym_004);
    backing[2] = crate::primitives::U256::from(__unsat_rerun_sym_005);

    *stack.data_mut() = backing;

    let _ = stack.exchange(__unsat_rerun_sym_006, __unsat_rerun_sym_007);
}

