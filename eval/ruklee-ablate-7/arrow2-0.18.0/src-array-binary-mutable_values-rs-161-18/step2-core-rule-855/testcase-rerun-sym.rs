#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-array-binary-mutable-values-rs-161-18-step2-core-rule-855-fd4aee75e1")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_array_binary_mutable_values_rs_161_18_step2_core_rule_855_fd4aee75e1() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let arr = crate::array::binary::mutable_values::MutableBinaryValuesArray::<i32>::try_new(
        crate::datatypes::DataType::Binary,
        crate::offset::Offsets::<i32>::try_from_iter([0usize, 1usize]).unwrap(),
        Vec::new(),
    )
    .unwrap();

    let _ = arr.value(__unsat_rerun_sym_000);
}

