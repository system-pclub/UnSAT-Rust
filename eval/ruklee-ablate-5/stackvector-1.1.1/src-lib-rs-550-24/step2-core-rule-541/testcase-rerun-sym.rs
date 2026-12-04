#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-550-24-step2-core-rule-541-17c332b39c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_550_24_step2_core_rule_534_17c332b39c() {
    let mut __unsat_rerun_sym_000 = 384306549822062592usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut v: crate::StackVec<[u8; 1]> = crate::StackVec::from_buf([7u8; 1]);
    v.length = __unsat_rerun_sym_000;
    let _ = v.remove(__unsat_rerun_sym_001);
}

