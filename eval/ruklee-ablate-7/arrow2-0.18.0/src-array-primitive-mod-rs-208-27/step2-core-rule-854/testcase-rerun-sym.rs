#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-array-primitive-mod-rs-208-27-step2-core-rule-854-d5d1f4572c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_array_primitive_mod_rs_208_27_step2_core_rule_854_d5d1f4572c() {
    let mut __unsat_rerun_sym_000 = 10i32;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let values = crate::buffer::Buffer::from(vec![__unsat_rerun_sym_000]);
    let arr = crate::array::primitive::PrimitiveArray::<i32>::from_inner(
        crate::datatypes::DataType::Int32,
        values,
        None,
    )
    .unwrap();

    let _ = arr.get(__unsat_rerun_sym_001);
}

