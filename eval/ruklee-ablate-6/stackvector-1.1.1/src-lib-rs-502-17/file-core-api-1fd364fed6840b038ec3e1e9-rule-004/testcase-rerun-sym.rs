#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-502-17-file-core-api-1fd364fed6840b038ec3e1e9-rule-004-d022d2d7a5")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_502_17_file_core_api_1fd364fed6840b038ec3e1e9_rule_004_d022d2d7a5() {
    let mut __unsat_rerun_sym_000 = 768609092524834817;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 768609092524834816;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut v: StackVec<[std::string::String; 1]> = StackVec::new();
    v.length = __unsat_rerun_sym_000;
    v.truncate(__unsat_rerun_sym_001);
}

