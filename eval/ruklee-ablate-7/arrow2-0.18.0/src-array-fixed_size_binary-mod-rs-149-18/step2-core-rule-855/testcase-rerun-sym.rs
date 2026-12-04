#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-array-fixed-size-binary-mod-rs-149-18-step2-core-rule-855-0db989a9e2")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_array_fixed_size_binary_mod_rs_149_18_step2_core_rule_855_0db989a9e2() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use crate::array::FixedSizeBinaryArray;
    use crate::buffer::Buffer;
    use crate::datatypes::DataType;

    let values: Buffer<u8> = vec![0x11u8].into();
    let data_type = DataType::FixedSizeBinary(__unsat_rerun_sym_000);
    let array = FixedSizeBinaryArray::new(data_type, values, None);

    let _ = array.value(__unsat_rerun_sym_001);
}

