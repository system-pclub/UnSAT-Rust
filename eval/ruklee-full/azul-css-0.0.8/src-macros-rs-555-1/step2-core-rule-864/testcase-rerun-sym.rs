#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-555-1-step2-core-rule-864-ec8281cc7a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_555_1_step2_core_rule_864_ec8281cc7a() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = [crate::corety::AzString::from_const_str("x")];
    let receiver = crate::corety::StringVecSlice {
        ptr: backing.as_ptr(),
        len: __unsat_rerun_sym_000,
    };
    let _ = receiver.as_slice();
}

