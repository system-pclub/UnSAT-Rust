#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-635-1-realloc-step2-supplement-20-c7fa817e5e")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_635_1_realloc_step2_supplement_20_c7fa817e5e() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut v = crate::css::CssDeclarationVec::with_capacity(__unsat_rerun_sym_000);
    let decl = crate::css::CssDeclaration::new_static(crate::props::property::CssProperty::text_color(
        crate::props::style::text::StyleTextColor {
            inner: crate::props::basic::color::ColorU::new_rgb(__unsat_rerun_sym_001, __unsat_rerun_sym_002, __unsat_rerun_sym_003),
        },
    ));
    v.push(decl);
}

