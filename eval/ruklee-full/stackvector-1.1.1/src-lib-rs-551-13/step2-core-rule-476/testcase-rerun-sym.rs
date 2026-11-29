#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-551-13-step2-core-rule-476-ab401964dc")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_551_13_step2_core_rule_476_ab401964dc() {
    let mut __unsat_rerun_sym_000 = 10u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 20u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut backing = [__unsat_rerun_sym_000, __unsat_rerun_sym_001];
    let mut v: StackVec<[u8; 2]> = StackVec::from_buf(backing);
    v.length = __unsat_rerun_sym_002;
    let _ = v.remove(__unsat_rerun_sym_003);
}

