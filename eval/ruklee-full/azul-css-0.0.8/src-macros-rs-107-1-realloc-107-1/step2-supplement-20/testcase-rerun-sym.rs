#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-107-1-realloc-107-1-step2-supplement-20-3ff4b84f76")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_107_1_realloc_107_1_step2_supplement_20_3ff4b84f76() {
    let mut __unsat_rerun_sym_000 = 15;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut v = crate::props::basic::geometry::LayoutRectVec::with_capacity(__unsat_rerun_sym_000);
    v.reserve(__unsat_rerun_sym_001);
}

