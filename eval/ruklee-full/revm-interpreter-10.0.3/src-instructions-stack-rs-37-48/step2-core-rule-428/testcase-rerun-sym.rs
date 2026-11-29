#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-instructions-stack-rs-37-48-step2-core-rule-428-bfb9320850")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_instructions_stack_rs_37_48_step2_core_rule_428_bfb9320850() {
    let mut __unsat_rerun_sym_000 = 0x11u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 33;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 10_000;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 10_000;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 32;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let code = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    let bytecode = crate::primitives::Bytecode::LegacyRaw(code.into());
    let contract = crate::Contract::new(
        crate::primitives::Bytes::new(),
        bytecode,
        None,
        crate::primitives::Address::ZERO,
        None,
        crate::primitives::Address::ZERO,
        crate::primitives::U256::ZERO,
    );

    let mut interpreter = crate::Interpreter::new(contract, __unsat_rerun_sym_002, __unsat_rerun_sym_003);
    interpreter.gas = crate::Gas::new(__unsat_rerun_sym_004);
    interpreter.stack.data_mut().clear();
    interpreter.stack.data_mut().push(crate::primitives::U256::ZERO);
    interpreter.instruction_pointer = core::ptr::null();

    let mut host = crate::DummyHost::default();
    crate::instructions::stack::push::<__unsat_rerun_sym_005, _>(&mut interpreter, &mut host);
}

