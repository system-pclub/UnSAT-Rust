#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-268-14-step2-core-rule-618-6a40f256f8")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_268_14_step2_core_rule_618_6a40f256f8() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 7.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 9.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut real_rows: Vec<Box<[f64]>> = vec![vec![1.25_f64].into_boxed_slice()];
    let mut imag_rows: Vec<Box<[f64]>> = vec![vec![2.5_f64].into_boxed_slice()];

    let mut real_ptrs: Vec<*mut f64> = real_rows
        .iter_mut()
        .map(|row| row.as_mut_ptr())
        .collect();
    let mut imag_ptrs: Vec<*mut f64> = imag_rows
        .iter_mut()
        .map(|row| row.as_mut_ptr())
        .collect();

    let mut matrix = crate::quest_bindings::ComplexMatrixN {
        complex_matrix: quest_sys::ComplexMatrixN {
            numQubits: 1,
            real: real_ptrs.as_mut_ptr(),
            imag: imag_ptrs.as_mut_ptr(),
        },
        dimension: __unsat_rerun_sym_000,
    };

    let _ = matrix.set(__unsat_rerun_sym_001, __unsat_rerun_sym_002, Complex64::new(__unsat_rerun_sym_003, __unsat_rerun_sym_004));
}

