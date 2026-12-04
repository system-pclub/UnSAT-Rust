#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interpreter-shared-memory-rs-271-29-step2-core-rule-855-6b92d41fdc")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interpreter_shared_memory_rs_271_29_step2_core_rule_855_6b92d41fdc() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0xAAu8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut mem = crate::SharedMemory::with_capacity(__unsat_rerun_sym_000);
    mem.new_context();
    mem.resize(__unsat_rerun_sym_001);

    let data = [__unsat_rerun_sym_002];
    mem.set_data(__unsat_rerun_sym_003, __unsat_rerun_sym_004, __unsat_rerun_sym_005, &data);
}

