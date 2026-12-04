#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-502-17-step2-core-rule-510-ca993203a7")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_502_17_step2_core_rule_510_ca993203a7() {
    let mut __unsat_rerun_sym_000 = 2305837559326703617usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 2305837559326703616usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut v: StackVec<[u8; 1]> = StackVec::from_buf([7]);
    v.length = __unsat_rerun_sym_000;
    v.truncate(__unsat_rerun_sym_001);
}

