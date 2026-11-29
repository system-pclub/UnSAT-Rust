#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-1481-1-step2-core-rule-864-583bc5db07")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_1481_1_step2_core_rule_864_583bc5db07() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = vec![crate::css::CssPathSelector::Global];
    let ptr = backing.as_ptr();
    let receiver = crate::css::CssPathSelectorVecSlice { ptr, len: __unsat_rerun_sym_000 };
    let _ = receiver.as_slice();
}

