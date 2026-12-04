#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-271-14-step2-core-rule-618-385e4af108")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_271_14_step2_core_rule_618_385e4af108() {
    let mut __unsat_rerun_sym_000 = 0.0f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0.0f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 2.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut real_row = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    let mut imag_row = vec![__unsat_rerun_sym_002; __unsat_rerun_sym_003];

    let complex_matrix = quest_sys::ComplexMatrixN {
        real: [real_row.as_mut_ptr()].as_mut_ptr(),
        imag: [imag_row.as_mut_ptr()].as_mut_ptr(),
        numQubits: 0,
    };

    let mut matrix = crate::quest_bindings::ComplexMatrixN {
        complex_matrix,
        dimension: __unsat_rerun_sym_004,
    };

    let _ = matrix.set(__unsat_rerun_sym_005, usize::MAX, Complex64::new(__unsat_rerun_sym_006, __unsat_rerun_sym_007));
}

