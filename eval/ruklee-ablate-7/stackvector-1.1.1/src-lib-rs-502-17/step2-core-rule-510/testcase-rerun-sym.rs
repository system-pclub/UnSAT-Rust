#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-502-17-step2-core-rule-510-ca993203a7")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_502_17_step2_core_rule_510_ca993203a7() {
    let mut __unsat_rerun_sym_000 = 2305837599630032897usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 2305837599630032896usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    type A = [std::string::String; 2];

    let mut v = StackVec::<A>::from_buf_and_len(
        [std::string::String::new(), std::string::String::new()],
        __unsat_rerun_sym_000,
    );

    v.truncate(__unsat_rerun_sym_001);
}

