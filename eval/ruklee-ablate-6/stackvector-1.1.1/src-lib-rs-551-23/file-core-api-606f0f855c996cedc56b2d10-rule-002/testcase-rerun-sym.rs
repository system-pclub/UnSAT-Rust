#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-551-23-file-core-api-606f0f855c996cedc56b2d10-rule-002-081cdd3030")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_551_23_file_core_api_606f0f855c996cedc56b2d10_rule_002_081cdd3030() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut v: StackVec<[u8; 2]> = StackVec::from_buf_and_len([10, 20], __unsat_rerun_sym_000);
    v.length = __unsat_rerun_sym_001;
    let _ = v.remove(__unsat_rerun_sym_002);
}

