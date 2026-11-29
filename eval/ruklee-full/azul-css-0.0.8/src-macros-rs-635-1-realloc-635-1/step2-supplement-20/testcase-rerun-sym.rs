#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-635-1-realloc-635-1-step2-supplement-20-133cf84b9f")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_635_1_realloc_635_1_step2_supplement_20_133cf84b9f() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 16_777_215;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut v = crate::css::CssDeclarationVec::with_capacity(__unsat_rerun_sym_000);
    v.reserve(__unsat_rerun_sym_001);
}

