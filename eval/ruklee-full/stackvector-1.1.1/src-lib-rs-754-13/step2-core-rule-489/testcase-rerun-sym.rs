#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-754-13-step2-core-rule-489-23c15eef19")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_754_13_step2_core_rule_489_23c15eef19() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 11u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 22u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 33u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut v: StackVec<[u8; 1]> = StackVec::new();
    v.length = __unsat_rerun_sym_000;

    let src = [__unsat_rerun_sym_001, __unsat_rerun_sym_002, __unsat_rerun_sym_003];
    v.insert_from_slice(__unsat_rerun_sym_004, &src);
}

