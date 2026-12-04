#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-502-17-step2-core-rule-510-5e5dca7dde")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_502_17_step2_core_rule_503_5e5dca7dde() {
    let mut __unsat_rerun_sym_000 = 768_609_027_674_341_377usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 768_609_027_674_341_376usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut v: StackVec<[u8; 1]> = StackVec::from_buf([7u8]);
    v.length = __unsat_rerun_sym_000;
    v.truncate(__unsat_rerun_sym_001);
}

