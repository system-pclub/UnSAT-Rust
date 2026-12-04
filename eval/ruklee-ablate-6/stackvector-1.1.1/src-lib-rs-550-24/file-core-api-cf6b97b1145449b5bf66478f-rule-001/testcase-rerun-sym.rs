#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-550-24-file-core-api-cf6b97b1145449b5bf66478f-rule-001-f43dd0e7e9")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_550_24_file_core_api_cf6b97b1145449b5bf66478f_rule_001_f43dd0e7e9() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut v: StackVec<[u8; 2]> = StackVec::from_buf_and_len([11, 22], __unsat_rerun_sym_000);
    v.length = __unsat_rerun_sym_001;
    let _ = v.remove(__unsat_rerun_sym_002);
}

