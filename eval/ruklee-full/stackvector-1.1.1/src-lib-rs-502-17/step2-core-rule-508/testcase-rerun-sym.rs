#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-502-17-step2-core-rule-508-9389d19e8b")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_502_17_step2_core_rule_508_9389d19e8b() {
    let mut __unsat_rerun_sym_000 = 1_537_223_017_480_847_361usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut v: StackVec<[u8; 1]> = StackVec::from_buf([7]);
    v.length = __unsat_rerun_sym_000;
    v.truncate(__unsat_rerun_sym_001);
}

