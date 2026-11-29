#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-110-1-realloc-step2-supplement-20-3bd85fc27e")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_110_1_realloc_step2_supplement_20_3bd85fc27e() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use crate::props::basic::length::FloatValue;
    use crate::props::basic::pixel::PixelValue;
    use crate::props::layout::grid::{GridTrackSizing, GridTrackSizingVec};

    let item = GridTrackSizing::Fixed(PixelValue {
        metric: crate::props::basic::length::SizeMetric::Px,
        number: FloatValue::const_new(__unsat_rerun_sym_000),
    });

    let mut v = GridTrackSizingVec::from_item(item);
    v.push(GridTrackSizing::Auto);
}

