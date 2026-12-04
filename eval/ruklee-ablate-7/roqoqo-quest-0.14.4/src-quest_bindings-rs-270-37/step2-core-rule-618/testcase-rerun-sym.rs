#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-270-37-step2-core-rule-618-dfc6f71538")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_270_37_step2_core_rule_618_dfc6f71538() {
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
    let mut real_buf = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    let mut imag_buf = vec![__unsat_rerun_sym_002; __unsat_rerun_sym_003];

    let mut row_ptrs_real = vec![real_buf.as_mut_ptr()];
    let mut row_ptrs_imag = vec![imag_buf.as_mut_ptr()];

    let mut m = crate::quest_bindings::ComplexMatrixN {
        complex_matrix: quest_sys::ComplexMatrixN {
            numQubits: 0,
            real: row_ptrs_real.as_mut_ptr(),
            imag: row_ptrs_imag.as_mut_ptr(),
        },
        dimension: usize::MAX,
    };

    let _ = m.set(
        __unsat_rerun_sym_004,
        __unsat_rerun_sym_005,
        num_complex::Complex64::new(__unsat_rerun_sym_006, __unsat_rerun_sym_007),
    );
}

