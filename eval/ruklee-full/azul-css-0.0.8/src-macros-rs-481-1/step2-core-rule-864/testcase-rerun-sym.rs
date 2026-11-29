#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-481-1-step2-core-rule-864-83b73dc5c6")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_481_1_step2_core_rule_864_83b73dc5c6() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = [crate::props::style::background::StyleBackgroundPosition {
        horizontal: crate::props::style::background::BackgroundPositionHorizontal::Left,
        vertical: crate::props::style::background::BackgroundPositionVertical::Top,
    }];

    let receiver = crate::props::style::background::StyleBackgroundPositionVecSlice {
        ptr: backing.as_ptr(),
        len: __unsat_rerun_sym_000,
    };

    let slice = receiver.as_slice();
    let _ = slice.len();
}

