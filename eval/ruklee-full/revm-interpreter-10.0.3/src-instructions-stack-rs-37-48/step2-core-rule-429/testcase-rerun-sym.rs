#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-instructions-stack-rs-37-48-step2-core-rule-429-613f51dcd1")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_instructions_stack_rs_37_48_step2_core_rule_429_613f51dcd1() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0x11;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0x22;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 0x33;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 0x44;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    let mut __unsat_rerun_sym_010 = 4;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_010, "__unsat_rerun_sym_010");
    let mut __unsat_rerun_sym_011 = 0x55;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_011, "__unsat_rerun_sym_011");
    let mut __unsat_rerun_sym_012 = 5;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_012, "__unsat_rerun_sym_012");
    let mut __unsat_rerun_sym_013 = 0x66;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_013, "__unsat_rerun_sym_013");
    let mut __unsat_rerun_sym_014 = 6;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_014, "__unsat_rerun_sym_014");
    let mut __unsat_rerun_sym_015 = 0x77;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_015, "__unsat_rerun_sym_015");
    let mut __unsat_rerun_sym_016 = 7;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_016, "__unsat_rerun_sym_016");
    let mut __unsat_rerun_sym_017 = 0x88;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_017, "__unsat_rerun_sym_017");
    let mut __unsat_rerun_sym_018 = 10_000;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_018, "__unsat_rerun_sym_018");
    let mut __unsat_rerun_sym_019 = 32;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_019, "__unsat_rerun_sym_019");
    use core::ptr;

    let mut host = crate::DummyHost::default();

    let mut backing = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    backing[__unsat_rerun_sym_002] = __unsat_rerun_sym_003;
    backing[__unsat_rerun_sym_004] = __unsat_rerun_sym_005;
    backing[__unsat_rerun_sym_006] = __unsat_rerun_sym_007;
    backing[__unsat_rerun_sym_008] = __unsat_rerun_sym_009;
    backing[__unsat_rerun_sym_010] = __unsat_rerun_sym_011;
    backing[__unsat_rerun_sym_012] = __unsat_rerun_sym_013;
    backing[__unsat_rerun_sym_014] = __unsat_rerun_sym_015;
    backing[__unsat_rerun_sym_016] = __unsat_rerun_sym_017;

    let ip = backing.as_ptr();

    let mut interpreter = crate::Interpreter::default();
    interpreter.instruction_pointer = ip;
    interpreter.gas = crate::Gas::new(__unsat_rerun_sym_018);
    interpreter.stack = crate::Stack::new();
    interpreter.stack.data_mut().clear();
    interpreter.instruction_result = crate::InstructionResult::Continue;

    crate::instructions::stack::push::<__unsat_rerun_sym_019, _>(&mut interpreter, &mut host);

    let _ = ptr::addr_of!(interpreter.instruction_pointer);
}

