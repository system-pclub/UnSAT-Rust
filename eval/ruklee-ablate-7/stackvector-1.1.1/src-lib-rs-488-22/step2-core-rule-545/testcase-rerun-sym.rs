#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-488-22-step2-core-rule-545-40ce10c4f3")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_488_22_step2_core_rule_545_40ce10c4f3() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut backing = [__unsat_rerun_sym_000; 1];
    let mut v: StackVec<[u8; 1]> = StackVec::from_buf_and_len(backing, __unsat_rerun_sym_001);

    let _ = v.pop();
}

