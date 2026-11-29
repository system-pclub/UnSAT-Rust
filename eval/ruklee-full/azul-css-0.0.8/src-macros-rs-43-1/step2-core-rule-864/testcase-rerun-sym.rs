#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-43-1-step2-core-rule-864-d81cb484a4")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_43_1_step2_core_rule_864_d81cb484a4() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = vec![crate::css::Css::empty()];
    let receiver = crate::css::CssVecSlice {
        ptr: backing.as_ptr(),
        len: __unsat_rerun_sym_000,
    };
    let s = receiver.as_slice();
    core::hint::black_box(s);
}

