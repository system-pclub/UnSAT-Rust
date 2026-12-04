#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-array-utf8-mutable-values-rs-197-18-step2-core-rule-855-6ac4abf8ca")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_array_utf8_mutable_values_rs_197_18_step2_core_rule_855_6ac4abf8ca() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use crate::array::utf8::MutableUtf8ValuesArray;
    use crate::offset::Offsets;

    let offsets = Offsets::<i32>::new_zeroed(__unsat_rerun_sym_000);
    let values = Vec::<u8>::new();

    let arr = MutableUtf8ValuesArray::<i32>::try_new(crate::datatypes::DataType::Utf8, offsets, values)
        .unwrap();

    let _ = arr.value(__unsat_rerun_sym_001);
}

