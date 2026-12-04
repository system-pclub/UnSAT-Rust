#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-array-union-mod-rs-295-18-step2-core-rule-854-fbff1f73b3")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_array_union_mod_rs_295_18_step2_core_rule_854_fbff1f73b3() {
    let mut __unsat_rerun_sym_000 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use crate::array::UnionArray;
    use crate::buffer::Buffer;
    use crate::datatypes::{DataType, Field, UnionMode};

    let types: Buffer<i8> = vec![7i8].into();

    let child = crate::array::new_empty_array(DataType::Int8);
    let fields = vec![child];

    let data_type = DataType::Union(
        vec![Field::new("f0", DataType::Int8, __unsat_rerun_sym_000)],
        None,
        UnionMode::Sparse,
    );

    let ua = UnionArray::new(data_type, types, fields, None);

    let _ = ua.index(__unsat_rerun_sym_001);
}

