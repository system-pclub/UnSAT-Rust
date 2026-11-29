#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-1306-1-step2-core-rule-864-86672f190a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_1306_1_step2_core_rule_864_86672f190a() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = vec![
        crate::dynamic_selector::CssPropertyWithConditions::simple(CssProperty::display(
            crate::props::layout::display::LayoutDisplay::Block,
        )),
    ];

    let receiver = crate::dynamic_selector::CssPropertyWithConditionsVecSlice {
        ptr: backing.as_ptr(),
        len: __unsat_rerun_sym_000,
    };

    let _ = receiver.as_slice();
}

