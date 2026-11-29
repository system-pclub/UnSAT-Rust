#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-63-1-step2-core-rule-864-85cd7a5799")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_63_1_step2_core_rule_864_85cd7a5799() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = [
        crate::props::layout::dimensions::CalcAstItem::Add,
        crate::props::layout::dimensions::CalcAstItem::Sub,
    ];

    let receiver = crate::props::layout::dimensions::CalcAstItemVecSlice {
        ptr: backing.as_ptr(),
        len: __unsat_rerun_sym_000,
    };

    let _ = receiver.as_slice();
}

