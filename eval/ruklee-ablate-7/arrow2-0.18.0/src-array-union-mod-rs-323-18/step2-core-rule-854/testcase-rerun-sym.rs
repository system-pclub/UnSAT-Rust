#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-array-union-mod-rs-323-18-step2-core-rule-854-802571a9bb")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_array_union_mod_rs_323_18_step2_core_rule_854_802571a9bb() {
    let mut __unsat_rerun_sym_000 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use crate::array::UnionArray;
    use crate::buffer::Buffer;
    use crate::datatypes::{DataType, Field, UnionMode};
    use crate::array::{new_empty_array, Array};

    let fields: Vec<Box<dyn Array>> = vec![new_empty_array(DataType::Boolean)];
    let types: Buffer<i8> = vec![0i8].into();

    let data_type = DataType::Union(
        vec![Field::new("a", DataType::Boolean, __unsat_rerun_sym_000)],
        None,
        UnionMode::Sparse,
    );

    let arr = UnionArray::new(data_type, types, fields, None);

    let _ = arr.value(__unsat_rerun_sym_001);
}

