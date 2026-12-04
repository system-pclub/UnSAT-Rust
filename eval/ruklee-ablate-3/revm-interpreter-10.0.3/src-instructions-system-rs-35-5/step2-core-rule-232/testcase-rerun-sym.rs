#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-instructions-system-rs-35-5-step2-core-rule-232-eb63a58a42")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_instructions_system_rs_35_5_step2_core_rule_232_eb63a58a42() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    use crate::primitives::{Bytecode, Bytes};
    use crate::{DummyHost, Gas, Interpreter};

    let bytecode = Bytecode::LegacyRaw(Bytes::from([0x38]));
    let contract = crate::Contract::new(
        Bytes::new(),
        bytecode,
        None,
        crate::primitives::Address::ZERO,
        None,
        crate::primitives::Address::ZERO,
        crate::primitives::U256::ZERO,
    );

    let mut interpreter = Interpreter::new(contract, __unsat_rerun_sym_000, __unsat_rerun_sym_001);
    interpreter.gas = Gas::new(__unsat_rerun_sym_002);
    interpreter.gas.erase_cost(__unsat_rerun_sym_003);

    let mut host = DummyHost::default();
    crate::instructions::system::codesize(&mut interpreter, &mut host);
}

