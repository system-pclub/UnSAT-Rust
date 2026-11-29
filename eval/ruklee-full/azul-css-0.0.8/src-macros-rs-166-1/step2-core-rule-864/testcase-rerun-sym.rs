#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-166-1-step2-core-rule-864-28a6aff0f1")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_166_1_step2_core_rule_864_28a6aff0f1() {
    let mut __unsat_rerun_sym_000 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = [
        crate::props::style::transform::StyleTransform::TranslateX(crate::props::basic::pixel::PixelValue::px(__unsat_rerun_sym_000)),
    ];

    let slice = crate::props::style::transform::StyleTransformVecSlice {
        ptr: backing.as_ptr(),
        len: 2,
    };

    let out = slice.as_slice();
    core::hint::black_box(out);
}

