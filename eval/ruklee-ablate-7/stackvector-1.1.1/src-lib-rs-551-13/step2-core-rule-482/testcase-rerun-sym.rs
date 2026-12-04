#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-551-13-step2-core-rule-482-16eba4ad82")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_551_13_step2_core_rule_482_16eba4ad82() {
    let mut __unsat_rerun_sym_000 = 10u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 20u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 30u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 40u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut backing = [__unsat_rerun_sym_000, __unsat_rerun_sym_001, __unsat_rerun_sym_002, __unsat_rerun_sym_003];
    let mut v: StackVec<[u8; 4]> = StackVec::from_buf(backing);
    v.length = __unsat_rerun_sym_004;
    let _ = v.remove(__unsat_rerun_sym_005);
}

