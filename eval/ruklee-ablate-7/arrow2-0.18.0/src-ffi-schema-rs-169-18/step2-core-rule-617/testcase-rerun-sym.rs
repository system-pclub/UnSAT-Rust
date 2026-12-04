#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-ffi-schema-rs-169-18-step2-core-rule-617-467b8dc98d")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_ffi_schema_rs_169_18_step2_core_rule_617_467b8dc98d() {
    let mut __unsat_rerun_sym_000 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 128;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let field = crate::datatypes::Field::new("x", crate::datatypes::DataType::Int32, __unsat_rerun_sym_000);
    let schema = crate::ffi::export_field_to_c(&field);

    let _ = schema.child(__unsat_rerun_sym_001);
}

