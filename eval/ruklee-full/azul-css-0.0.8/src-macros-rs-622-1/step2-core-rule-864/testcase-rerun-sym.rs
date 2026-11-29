#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-622-1-step2-core-rule-864-9b9d1959fe")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_622_1_step2_core_rule_864_9b9d1959fe() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = [crate::props::style::background::StyleBackgroundSize::Contain];
    let receiver = crate::props::style::background::StyleBackgroundSizeVecSlice {
        ptr: backing.as_ptr(),
        len: __unsat_rerun_sym_000,
    };
    let _ = receiver.as_slice();
}

