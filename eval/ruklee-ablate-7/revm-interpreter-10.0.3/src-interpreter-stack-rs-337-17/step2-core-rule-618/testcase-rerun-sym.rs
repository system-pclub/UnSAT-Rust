#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-stack-rs-337-17-step2-core-rule-618-cacd8901da")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_stack_rs_337_17_step2_core_rule_611_cacd8901da() {
    let mut __unsat_rerun_sym_000 = 8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0x1111u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0x2222u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1_000_000;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0xAA;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0xBB;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 0xCC;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 0xDD;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 0xEE;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    use crate::{DummyHost, Interpreter, Stack};
    use revm_primitives::{Bytes, Bytecode, U256};

    let mut stack = Stack::new();

    let mut backing = Vec::with_capacity(__unsat_rerun_sym_000);
    backing.push(U256::from(__unsat_rerun_sym_001));
    backing.push(U256::from(__unsat_rerun_sym_002));
    stack.data_mut().extend(backing);

    let bytecode = Bytecode::LegacyRaw(Bytes::from([0x00]));
    let contract = crate::Contract::new(
        Bytes::new(),
        bytecode,
        None,
        Default::default(),
        None,
        Default::default(),
        U256::ZERO,
    );

    let mut interp = Interpreter::new(contract, __unsat_rerun_sym_003, __unsat_rerun_sym_004);
    interp.stack = stack;

    let mut host = DummyHost::default();

    let slice: &[u8] = &[__unsat_rerun_sym_005, __unsat_rerun_sym_006, __unsat_rerun_sym_007, __unsat_rerun_sym_008, __unsat_rerun_sym_009];
    let _ = interp.stack.push_slice(slice);
}

