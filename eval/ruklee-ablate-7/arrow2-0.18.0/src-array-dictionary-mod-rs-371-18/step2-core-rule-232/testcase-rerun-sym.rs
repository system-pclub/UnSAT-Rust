#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-array-dictionary-mod-rs-371-18-step2-core-rule-232-28e2e1ce16")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_array_dictionary_mod_rs_371_18_step2_core_rule_232_28e2e1ce16() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let keys = crate::array::primitive::Int32Array::from_vec(vec![__unsat_rerun_sym_000]);
    let values = crate::array::new_empty_array(crate::datatypes::DataType::Int32);
    let dict = crate::array::dictionary::DictionaryArray::<i32>::try_from_keys(keys, values)
        .unwrap();
    let _ = dict.key_value(__unsat_rerun_sym_001);
}

