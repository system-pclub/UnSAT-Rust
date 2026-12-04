#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-array-primitive-mutable-rs-315-18-step2-core-rule-861-4c9a3d0a32")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_array_primitive_mutable_rs_315_18_step2_core_rule_861_4c9a3d0a32() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 11;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0i32;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut a = crate::array::primitive::mutable::MutablePrimitiveArray::<i32>::with_capacity(__unsat_rerun_sym_000);
    a.push(Some(__unsat_rerun_sym_001));

    let idx = __unsat_rerun_sym_002;
    let val = Some(__unsat_rerun_sym_003);

    a.set(idx, val);

    let _ = a;
}

