#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-110-1-realloc-110-1-step2-supplement-20-f356d9ef49")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_110_1_realloc_110_1_step2_supplement_20_f356d9ef49() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 100580391677949270usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    use crate::props::basic::length::FloatValue;
    use crate::props::basic::pixel::PixelValue;
    use crate::props::layout::grid::{GridTrackSizing, GridTrackSizingVec};

    let _prefix_ok = GridTrackSizing::Fixed(PixelValue::const_px(__unsat_rerun_sym_000));

    let mut v = GridTrackSizingVec::with_capacity(__unsat_rerun_sym_001);
    let _ = GridTrackSizingVec::from_const_slice(&[GridTrackSizing::Auto]);

    v.reserve(__unsat_rerun_sym_002);
}

