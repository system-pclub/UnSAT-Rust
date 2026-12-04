#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-346-17-step2-core-rule-618-230c9eaad7")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_346_17_step2_core_rule_611_230c9eaad7() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use crate::{Stack, STACK_LIMIT};

    let mut stack = Stack::new();

    let mut backing = vec![crate::primitives::U256::ZERO; __unsat_rerun_sym_000];
    backing.reserve_exact(STACK_LIMIT - backing.len());
    *stack.data_mut() = backing;

    let slice = [__unsat_rerun_sym_001; 33];
    let _ = stack.push_slice(&slice);
}

