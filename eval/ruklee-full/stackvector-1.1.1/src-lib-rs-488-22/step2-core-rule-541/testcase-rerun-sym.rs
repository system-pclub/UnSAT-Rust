#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-488-22-step2-core-rule-541-d2a7e11010")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_488_22_step2_core_rule_534_d2a7e11010() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut v: StackVec<[u8; 1]> = StackVec::new();
    v.data = core::mem::MaybeUninit::new([0u8; 1]);
    v.length = __unsat_rerun_sym_000;
    let _ = v.pop();
}

