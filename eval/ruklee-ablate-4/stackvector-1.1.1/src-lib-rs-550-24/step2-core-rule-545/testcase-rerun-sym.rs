#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-550-24-step2-core-rule-545-7e2159cf87")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_550_24_step2_core_rule_538_7e2159cf87() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1537223002070188032usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut v: StackVec<[(); 1]> = StackVec::new();
    v.length = __unsat_rerun_sym_000;
    let _ = v.remove(__unsat_rerun_sym_001);
}

