#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-550-24-step2-core-rule-545-baa9a46f59")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_550_24_step2_core_rule_545_baa9a46f59() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    type A = [std::string::String; 1];

    let mut v: StackVec<A> = StackVec::from_buf_and_len([std::string::String::from("x")], __unsat_rerun_sym_000);
    let _ = v.remove(__unsat_rerun_sym_001);
}

