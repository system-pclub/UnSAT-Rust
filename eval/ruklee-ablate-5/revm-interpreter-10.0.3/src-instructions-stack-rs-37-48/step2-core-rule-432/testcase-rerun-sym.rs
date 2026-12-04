#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-instructions-stack-rs-37-48-step2-core-rule-432-352a467dd2")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_instructions_stack_rs_37_48_step2_core_rule_425_352a467dd2() {
    let mut __unsat_rerun_sym_000 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 32;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut interpreter = Interpreter::default();

    interpreter.gas = crate::gas::Gas::new(__unsat_rerun_sym_000);
    interpreter.instruction_pointer = core::ptr::null();

    let mut stack = interpreter.stack;
    *stack.data_mut() = Vec::new();
    interpreter.stack = stack;

    let mut host = crate::host::DummyHost::default();

    crate::instructions::stack::push::<__unsat_rerun_sym_001, crate::host::DummyHost>(&mut interpreter, &mut host);
}

