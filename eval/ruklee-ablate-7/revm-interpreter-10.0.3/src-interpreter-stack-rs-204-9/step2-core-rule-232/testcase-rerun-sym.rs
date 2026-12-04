#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-204-9-step2-core-rule-232-5a854bd6f9")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_204_9_step2_core_rule_232_5a854bd6f9() {
    let mut stack = crate::Stack::new();

    *stack.data_mut() = Vec::with_capacity(crate::STACK_LIMIT);

    let value = crate::primitives::U256::ZERO;
    let _ = stack.push(value);
}

