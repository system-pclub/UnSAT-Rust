#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-409-1-step2-core-rule-864-46464cf908")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_409_1_step2_core_rule_864_46464cf908() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = [crate::props::style::background::NormalizedRadialColorStop::new(
        crate::props::basic::angle::AngleValue::zero(),
        crate::props::basic::color::ColorU::red(),
    )];

    let receiver = crate::props::style::background::NormalizedRadialColorStopVecSlice {
        ptr: backing.as_ptr(),
        len: __unsat_rerun_sym_000,
    };

    let _ = receiver.as_slice();
}

