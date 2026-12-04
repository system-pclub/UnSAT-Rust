#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-817-13-step2-core-rule-879-4893e1eade")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_817_13_step2_core_rule_879_4893e1eade() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let backing = [__unsat_rerun_sym_000; 1];
    let v: StackVec<[u8; 1]> = StackVec::from_buf_and_len(backing, usize::MAX - __unsat_rerun_sym_001);
    let _ = <StackVec<[u8; 1]> as ops::Deref>::deref(&v);
}

