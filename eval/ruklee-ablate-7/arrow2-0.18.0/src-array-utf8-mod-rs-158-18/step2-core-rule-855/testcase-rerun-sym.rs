#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-array-utf8-mod-rs-158-18-step2-core-rule-855-55ff0a865e")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_array_utf8_mod_rs_158_18_step2_core_rule_855_55ff0a865e() {
    let mut __unsat_rerun_sym_000 = 18446744073709551614usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use crate::array::Utf8Array;
    use crate::buffer::Buffer;
    use crate::datatypes::DataType;
    use crate::offset::OffsetsBuffer;

    let offsets: OffsetsBuffer<i32> = vec![0i32, 1i32].try_into().unwrap();
    let values: Buffer<u8> = vec![b'a'].into();

    let arr = Utf8Array::<i32>::try_new(DataType::Utf8, offsets, values, None).unwrap();

    let _ = arr.value(__unsat_rerun_sym_000);
}

