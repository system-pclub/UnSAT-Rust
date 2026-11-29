#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-685-1-step2-core-rule-864-5363b936e6")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_685_1_step2_core_rule_864_5363b936e6() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = [crate::props::style::background::StyleBackgroundRepeat::NoRepeat];
    let receiver = crate::props::style::background::StyleBackgroundRepeatVecSlice {
        ptr: backing.as_ptr(),
        len: __unsat_rerun_sym_000,
    };
    let s = receiver.as_slice();
    let _ = s.len();
}

