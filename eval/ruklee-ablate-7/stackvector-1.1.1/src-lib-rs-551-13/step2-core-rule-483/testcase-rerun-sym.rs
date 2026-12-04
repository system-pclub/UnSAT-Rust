#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-551-13-step2-core-rule-483-cbafd1b102")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_551_13_step2_core_rule_483_cbafd1b102() {
    let mut __unsat_rerun_sym_000 = 10u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 20u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 30u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 1u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut backing = [__unsat_rerun_sym_000, __unsat_rerun_sym_001, __unsat_rerun_sym_002];
    let mut v: StackVec<[u8; 3]> = StackVec::from_buf_and_len(backing, __unsat_rerun_sym_003);

    let _ = v.remove(__unsat_rerun_sym_004);

    let mut short_backing = [__unsat_rerun_sym_005];
    let mut short_v: StackVec<[u8; 1]> = StackVec::from_buf_and_len(short_backing, __unsat_rerun_sym_006);
    let _ = short_v.remove(__unsat_rerun_sym_007);
}

