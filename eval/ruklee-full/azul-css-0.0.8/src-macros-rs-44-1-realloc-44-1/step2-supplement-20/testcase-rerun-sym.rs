#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-44-1-realloc-44-1-step2-supplement-20-a634fb2009")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_44_1_realloc_44_1_step2_supplement_20_a634fb2009() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 70_380_117_091_983_429usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut v = crate::css::CssVec::with_capacity(__unsat_rerun_sym_000);
    v.reserve(__unsat_rerun_sym_001);
}

