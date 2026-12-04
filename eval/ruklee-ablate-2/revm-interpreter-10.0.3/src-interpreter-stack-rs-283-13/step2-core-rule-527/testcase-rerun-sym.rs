#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-283-13-step2-core-rule-527-ec566f4d6a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_283_13_step2_core_rule_527_ec566f4d6a() {
    let mut __unsat_rerun_sym_000 = 0x11u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0x22u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0x33u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0x44u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0x55u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0x66u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0x77u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 0x88u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 0x99u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 0xaau64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    let mut __unsat_rerun_sym_010 = 0xbbu64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_010, "__unsat_rerun_sym_010");
    let mut __unsat_rerun_sym_011 = 0xccu64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_011, "__unsat_rerun_sym_011");
    let mut __unsat_rerun_sym_012 = 9usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_012, "__unsat_rerun_sym_012");
    let mut __unsat_rerun_sym_013 = 2usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_013, "__unsat_rerun_sym_013");
    let mut stack = crate::Stack::new();

    let mut backing = vec![
        crate::primitives::U256::from(__unsat_rerun_sym_000),
        crate::primitives::U256::from(__unsat_rerun_sym_001),
        crate::primitives::U256::from(__unsat_rerun_sym_002),
        crate::primitives::U256::from(__unsat_rerun_sym_003),
        crate::primitives::U256::from(__unsat_rerun_sym_004),
        crate::primitives::U256::from(__unsat_rerun_sym_005),
        crate::primitives::U256::from(__unsat_rerun_sym_006),
        crate::primitives::U256::from(__unsat_rerun_sym_007),
        crate::primitives::U256::from(__unsat_rerun_sym_008),
        crate::primitives::U256::from(__unsat_rerun_sym_009),
        crate::primitives::U256::from(__unsat_rerun_sym_010),
        crate::primitives::U256::from(__unsat_rerun_sym_011),
    ];

    *stack.data_mut() = backing;

    let n = __unsat_rerun_sym_012;
    let m = __unsat_rerun_sym_013;

    let _ = stack.exchange(n, m);
}

