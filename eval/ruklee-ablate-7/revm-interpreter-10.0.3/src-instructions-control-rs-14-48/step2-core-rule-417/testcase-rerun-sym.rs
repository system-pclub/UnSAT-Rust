#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-instructions-control-rs-14-48-step2-core-rule-417-b31703502f")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_instructions_control_rs_14_48_step2_core_rule_410_b31703502f() {
    let mut __unsat_rerun_sym_000 = 0x00u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0x00u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = true;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    use revm_primitives::{Bytecode, Bytes};

    let code = Bytes::from(vec![__unsat_rerun_sym_000, __unsat_rerun_sym_001]);
    let bytecode = Bytecode::LegacyRaw(code);
    let contract = crate::Contract::new(
        Bytes::new(),
        bytecode,
        None,
        revm_primitives::Address::ZERO,
        None,
        revm_primitives::Address::ZERO,
        revm_primitives::U256::ZERO,
    );

    let mut interpreter = crate::Interpreter::new(contract, __unsat_rerun_sym_002, __unsat_rerun_sym_003);
    interpreter.is_eof = __unsat_rerun_sym_004;
    interpreter.gas = crate::Gas::new(__unsat_rerun_sym_005);

    let mut host = crate::DummyHost::default();
    crate::instructions::control::rjump(&mut interpreter, &mut host);
}

