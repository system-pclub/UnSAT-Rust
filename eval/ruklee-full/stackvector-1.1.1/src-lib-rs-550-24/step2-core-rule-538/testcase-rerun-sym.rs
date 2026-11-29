#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-550-24-step2-core-rule-538-7e2159cf87")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_550_24_step2_core_rule_538_7e2159cf87() {
    let mut __unsat_rerun_sym_000 = 0u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let buf = [__unsat_rerun_sym_000; 1];
    let mut v: StackVec<[u64; 1]> = StackVec::from_buf(buf);
    v.length = __unsat_rerun_sym_001;
    let _ = v.remove(__unsat_rerun_sym_002);
}

