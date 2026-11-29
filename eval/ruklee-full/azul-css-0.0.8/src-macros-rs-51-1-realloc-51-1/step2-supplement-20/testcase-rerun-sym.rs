#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-51-1-realloc-51-1-step2-supplement-20-d0ebbdb9f0")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_51_1_realloc_51_1_step2_supplement_20_d0ebbdb9f0() {
    let mut __unsat_rerun_sym_000 = 20_671_213;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let rule = crate::css::CssRuleBlock::new(
        crate::css::CssPath::new(vec![crate::css::CssPathSelector::Global]),
        Vec::new(),
    );

    let mut v = crate::css::CssRuleBlockVec::from_vec(vec![rule]);
    v.reserve(__unsat_rerun_sym_000);
}

