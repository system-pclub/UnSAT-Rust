#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-488-22-step2-core-rule-538-32600dfd39")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_488_22_step2_core_rule_538_32600dfd39() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 2305837650324750337usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let buf = [__unsat_rerun_sym_000; 1];
    let mut v: StackVec<[u8; 1]> = StackVec::from_buf(buf);
    v.length = __unsat_rerun_sym_001;
    let _ = v.pop();
}

