#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-instructions-stack-rs-37-48-step2-core-rule-432-a5124151b5")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_instructions_stack_rs_37_48_step2_core_rule_432_a5124151b5() {
    let mut __unsat_rerun_sym_000 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 32;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let code: crate::primitives::Bytes = vec![0x00u8; 33].into();
    let bytecode = crate::primitives::Bytecode::LegacyRaw(code);
    let contract = crate::Contract::new(
        crate::primitives::Bytes::new(),
        bytecode,
        None,
        crate::primitives::Address::ZERO,
        None,
        crate::primitives::Address::ZERO,
        crate::primitives::U256::ZERO,
    );

    let mut interpreter = crate::Interpreter::new(contract, __unsat_rerun_sym_000, __unsat_rerun_sym_001);
    interpreter.stack.data_mut().clear();

    let mut host = crate::DummyHost::default();
    crate::instructions::stack::push::<__unsat_rerun_sym_002, _>(&mut interpreter, &mut host);
}

