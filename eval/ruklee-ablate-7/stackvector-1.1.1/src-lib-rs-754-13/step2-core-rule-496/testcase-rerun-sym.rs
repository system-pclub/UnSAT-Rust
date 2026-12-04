#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-754-13-step2-core-rule-496-23b157dc3c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_754_13_step2_core_rule_496_23b157dc3c() {
    let mut __unsat_rerun_sym_000 = 0u16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 11u16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 22u16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 33u16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut backing = [__unsat_rerun_sym_000; 2];
    let mut v: StackVec<[u16; 2]> = StackVec::from_buf_and_len(backing, __unsat_rerun_sym_001);

    let src = [__unsat_rerun_sym_002, __unsat_rerun_sym_003, __unsat_rerun_sym_004];
    v.insert_from_slice(__unsat_rerun_sym_005, &src[..2]);
}

