#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-50-1-step2-core-rule-864-25460dc37a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_50_1_step2_core_rule_864_25460dc37a() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = [crate::css::CssRuleBlock {
        path: crate::css::CssPath::new(Vec::new()),
        declarations: crate::css::CssDeclarationVec::new(),
        conditions: crate::dynamic_selector::DynamicSelectorVec::new(),
        priority: __unsat_rerun_sym_000,
    }];

    let receiver = crate::css::CssRuleBlockVecSlice {
        ptr: backing.as_ptr(),
        len: 1,
    };

    let _ = receiver.as_slice();
}

