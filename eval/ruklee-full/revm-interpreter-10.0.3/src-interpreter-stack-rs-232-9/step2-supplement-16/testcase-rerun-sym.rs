#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-232-9-step2-supplement-16-be6521fec2")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_232_9_step2_supplement_16_be6521fec2() {
    let mut __unsat_rerun_sym_000 = 0x11u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0x22u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut stack = crate::Stack::new();
    stack.data_mut().push(crate::primitives::U256::from(__unsat_rerun_sym_000));
    stack.data_mut().push(crate::primitives::U256::from(__unsat_rerun_sym_001));

    let _ = stack.dup(__unsat_rerun_sym_002);
}

