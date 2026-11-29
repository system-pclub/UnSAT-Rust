#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-634-1-step2-core-rule-864-f524cf1339")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_634_1_step2_core_rule_864_f524cf1339() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = vec![
        crate::css::CssDeclaration::new_static(crate::props::property::CssProperty::text_decoration(
            crate::props::style::text::StyleTextDecoration::None,
        )),
    ];

    let receiver = crate::css::CssDeclarationVecSlice {
        ptr: backing.as_ptr(),
        len: __unsat_rerun_sym_000,
    };

    let _ = receiver.as_slice();
}

