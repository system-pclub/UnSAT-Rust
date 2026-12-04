#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-268-14-step2-core-rule-618-c60ae28e68")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_268_14_step2_core_rule_611_c60ae28e68() {
    let mut __unsat_rerun_sym_000 = 0.0_f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0.0_f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 2.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut real_row = [__unsat_rerun_sym_000; 1];
    let real_row_ptr = real_row.as_mut_ptr();

    let mut real_rows: [*mut f64; 1] = [real_row_ptr];
    let real_rows_ptr = real_rows.as_mut_ptr();

    let mut imag_row = [__unsat_rerun_sym_001; 1];
    let imag_row_ptr = imag_row.as_mut_ptr();

    let mut imag_rows: [*mut f64; 1] = [imag_row_ptr];
    let imag_rows_ptr = imag_rows.as_mut_ptr();

    let mut matrix = crate::quest_bindings::ComplexMatrixN {
        complex_matrix: quest_sys::ComplexMatrixN {
            numQubits: 0,
            real: real_rows_ptr,
            imag: imag_rows_ptr,
        },
        dimension: usize::MAX,
    };

    let _ = matrix.set(__unsat_rerun_sym_002, __unsat_rerun_sym_003, num_complex::Complex64::new(__unsat_rerun_sym_004, __unsat_rerun_sym_005));
}

