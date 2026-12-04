#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-502-17-step2-core-rule-508-9389d19e8b")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_502_17_step2_core_rule_508_9389d19e8b() {
    let mut __unsat_rerun_sym_000 = 2305837554002034689usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 2305837554002034688usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut v: StackVec<[std::string::String; 1]> = StackVec::new();
    v.length = __unsat_rerun_sym_000;
    v.truncate(__unsat_rerun_sym_001);
}

