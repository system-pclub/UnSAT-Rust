#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-538-1-step2-core-rule-864-f2a8be932a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_538_1_step2_core_rule_864_f2a8be932a() {
    let mut __unsat_rerun_sym_000 = 1.0f32;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 2.0f32;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let backing = [__unsat_rerun_sym_000, __unsat_rerun_sym_001];
    let s = crate::corety::F32VecSlice {
        ptr: backing.as_ptr(),
        len: 3,
    };
    let _ = s.as_slice();
}

