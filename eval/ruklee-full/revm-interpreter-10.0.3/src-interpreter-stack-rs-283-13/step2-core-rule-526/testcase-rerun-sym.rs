#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-283-13-step2-core-rule-526-679f7dfacb")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_283_13_step2_core_rule_526_679f7dfacb() {
    let mut __unsat_rerun_sym_000 = 240;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 11u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 22u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 33u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 44u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 55u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 66u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 77u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 88u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 6;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    let mut __unsat_rerun_sym_010 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_010, "__unsat_rerun_sym_010");
    let mut stack = crate::Stack::new();

    let data = stack.data_mut();
    data.clear();
    data.reserve_exact(__unsat_rerun_sym_000);
    data.push(crate::primitives::U256::from(__unsat_rerun_sym_001));
    data.push(crate::primitives::U256::from(__unsat_rerun_sym_002));
    data.push(crate::primitives::U256::from(__unsat_rerun_sym_003));
    data.push(crate::primitives::U256::from(__unsat_rerun_sym_004));
    data.push(crate::primitives::U256::from(__unsat_rerun_sym_005));
    data.push(crate::primitives::U256::from(__unsat_rerun_sym_006));
    data.push(crate::primitives::U256::from(__unsat_rerun_sym_007));
    data.push(crate::primitives::U256::from(__unsat_rerun_sym_008));

    let _ = stack.exchange(__unsat_rerun_sym_009, __unsat_rerun_sym_010);
}

