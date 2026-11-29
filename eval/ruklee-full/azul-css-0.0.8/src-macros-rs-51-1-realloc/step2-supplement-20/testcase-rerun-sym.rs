#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-51-1-realloc-step2-supplement-20-e746858fc4")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_51_1_realloc_step2_supplement_20_e746858fc4() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let path = crate::css::CssPath::new(vec![crate::css::CssPathSelector::Global]);
    let block = crate::css::CssRuleBlock::new(path, Vec::new());

    let mut v = crate::css::CssRuleBlockVec::with_capacity(__unsat_rerun_sym_000);
    v.push(block);
}

