#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-270-37-file-core-api-a9061dacc1b7a7c0a80cb596-rule-002-f067391a2e")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_270_37_file_core_api_a9061dacc1b7a7c0a80cb596_rule_002_f067391a2e() {
    let mut __unsat_rerun_sym_000 = 0.0f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0.0f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 2.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut real_rows: [*mut f64; 1] = [std::ptr::null_mut()];
    let mut imag_rows: [*mut f64; 1] = [std::ptr::null_mut()];
    let mut real_buf = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    let mut imag_buf = vec![__unsat_rerun_sym_002; __unsat_rerun_sym_003];

    real_rows[0] = real_buf.as_mut_ptr();
    imag_rows[0] = imag_buf.as_mut_ptr();

    let mut receiver = crate::quest_bindings::ComplexMatrixN {
        complex_matrix: quest_sys::ComplexMatrixN {
            numQubits: 0,
            real: real_rows.as_mut_ptr(),
            imag: imag_rows.as_mut_ptr(),
        },
        dimension: usize::MAX,
    };

    let _ = receiver.set(
        __unsat_rerun_sym_004,
        __unsat_rerun_sym_005,
        num_complex::Complex64::new(__unsat_rerun_sym_006, __unsat_rerun_sym_007),
    );
}

