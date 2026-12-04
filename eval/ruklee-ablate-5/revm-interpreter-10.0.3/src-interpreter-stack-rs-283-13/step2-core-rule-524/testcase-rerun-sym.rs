#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-283-13-step2-core-rule-524-aa4942dfcd")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_283_13_step2_core_rule_517_aa4942dfcd() {
    let mut __unsat_rerun_sym_000 = 11u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 22u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 33u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 2usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut stack = crate::Stack::new();

    let mut backing = vec![
        revm_primitives::U256::from(__unsat_rerun_sym_000),
        revm_primitives::U256::from(__unsat_rerun_sym_001),
        revm_primitives::U256::from(__unsat_rerun_sym_002),
    ];
    *stack.data_mut() = backing;

    let n = __unsat_rerun_sym_003;
    let m = __unsat_rerun_sym_004;

    let _ = stack.exchange(n, m);
}

