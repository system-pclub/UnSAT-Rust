#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-551-13-step2-core-rule-477-02c3eada4d")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_551_13_step2_core_rule_477_02c3eada4d() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut backing = Vec::from([10u8, 20u8, 30u8, 40u8]);
    let mut v: StackVec<[u8; 4]> = StackVec::from_vec(backing);
    v.length = __unsat_rerun_sym_000;
    let _ = v.remove(__unsat_rerun_sym_001);
}

