#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-649-29-step2-core-rule-543-72da5f9535")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_649_29_step2_core_rule_543_72da5f9535() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut v: StackVec<[u8; 2]> = StackVec::new();
    v.data = core::mem::MaybeUninit::new([0u8; 2]);
    v.length = __unsat_rerun_sym_000;
    let _ = v.into_inner();
}

