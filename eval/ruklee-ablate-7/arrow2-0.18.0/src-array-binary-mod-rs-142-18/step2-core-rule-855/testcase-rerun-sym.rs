#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-array-binary-mod-rs-142-18-step2-core-rule-855-e5e035437f")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_array_binary_mod_rs_142_18_step2_core_rule_855_e5e035437f() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use crate::array::BinaryArray;
    use crate::buffer::Buffer;
    use crate::datatypes::DataType;
    use crate::offset::OffsetsBuffer;

    let offsets = OffsetsBuffer::<i32>::try_from(vec![0i32, 2i32]).unwrap();
    let values: Buffer<u8> = vec![1u8, 2u8].into();
    let array = BinaryArray::<i32>::try_new(DataType::Binary, offsets, values, None).unwrap();

    let _ = array.value(__unsat_rerun_sym_000);
}

