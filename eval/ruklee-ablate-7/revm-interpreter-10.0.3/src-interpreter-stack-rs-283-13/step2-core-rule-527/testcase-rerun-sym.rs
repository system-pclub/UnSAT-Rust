#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-283-13-step2-core-rule-527-ec566f4d6a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_283_13_step2_core_rule_527_ec566f4d6a() {
    let mut __unsat_rerun_sym_000 = 4;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 11u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 22u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 33u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 1usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut stack = crate::Stack::new();

    let mut backing = Vec::with_capacity(__unsat_rerun_sym_000);
    backing.push(crate::primitives::U256::from(__unsat_rerun_sym_001));
    backing.push(crate::primitives::U256::from(__unsat_rerun_sym_002));
    backing.push(crate::primitives::U256::from(__unsat_rerun_sym_003));
    stack.data_mut().extend(backing);

    let n = __unsat_rerun_sym_004;
    let m = __unsat_rerun_sym_005;

    let _ = stack.exchange(n, m);
}

