#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-78-1-realloc-78-1-step2-supplement-20-6939f32cd3")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_78_1_realloc_78_1_step2_supplement_20_6939f32cd3() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 51_040_814_836_176_215usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut v = crate::props::layout::dimensions::CalcAstItemVec::with_capacity(__unsat_rerun_sym_000);
    v.reserve(__unsat_rerun_sym_001);
}

