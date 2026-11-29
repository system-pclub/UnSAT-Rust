#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-50-1-step2-core-rule-865-bf0c2ee1ac")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_50_1_step2_core_rule_865_bf0c2ee1ac() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = vec![crate::css::CssRuleBlock::new(
        crate::css::CssPath::new(vec![crate::css::CssPathSelector::Global]),
        Vec::new(),
    )];

    let receiver = crate::css::CssRuleBlockVecSlice {
        ptr: backing.as_ptr(),
        len: __unsat_rerun_sym_000,
    };

    let s = receiver.as_slice();
    let _ = s.len();
}

