#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-77-1-step2-core-rule-864-2834a2676c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_77_1_step2_core_rule_864_2834a2676c() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let backing = [crate::props::style::background::StyleBackgroundContent::Color(
        crate::props::basic::color::ColorU::new_rgb(__unsat_rerun_sym_000, __unsat_rerun_sym_001, __unsat_rerun_sym_002),
    )];

    let receiver = crate::props::style::background::StyleBackgroundContentVecSlice {
        ptr: backing.as_ptr(),
        len: 1,
    };

    let s = receiver.as_slice();
    let _ = s.len();
}

