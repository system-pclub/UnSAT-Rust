#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-204-9-step2-supplement-16-c457594e63")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_204_9_step2_supplement_16_c457594e63() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut stack = crate::Stack::new();

    let data = stack.data_mut();
    data.reserve_exact(__unsat_rerun_sym_000);

    let _ = stack.push(crate::primitives::U256::ZERO);
}

