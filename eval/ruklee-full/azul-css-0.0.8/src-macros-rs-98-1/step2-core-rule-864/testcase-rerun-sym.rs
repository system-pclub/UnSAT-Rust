#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-98-1-step2-core-rule-864-1009fdccda")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_98_1_step2_core_rule_864_1009fdccda() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use crate::props::layout::grid::{GridTrackSizing, GridTrackSizingVecSlice};

    let backing = [GridTrackSizing::Auto];
    let receiver = GridTrackSizingVecSlice {
        ptr: backing.as_ptr(),
        len: __unsat_rerun_sym_000,
    };

    let _ = receiver.as_slice();
}

