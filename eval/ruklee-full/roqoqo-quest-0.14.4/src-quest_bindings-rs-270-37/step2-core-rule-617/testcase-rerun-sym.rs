#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-270-37-step2-core-rule-617-0224967cd5")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_270_37_step2_core_rule_617_0224967cd5() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 7.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 9.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let real_rows: Vec<Box<[f64]>> = vec![vec![11.0_f64, 12.0_f64].into_boxed_slice()];
    let imag_rows: Vec<Box<[f64]>> = vec![vec![21.0_f64].into_boxed_slice()];

    let real_ptrs: Vec<*mut f64> = real_rows
        .iter()
        .map(|row| row.as_ptr() as *mut f64)
        .collect();
    let imag_ptrs: Vec<*mut f64> = imag_rows
        .iter()
        .map(|row| row.as_ptr() as *mut f64)
        .collect();

    let mut receiver = crate::ComplexMatrixN {
        complex_matrix: quest_sys::ComplexMatrixN {
            real: real_ptrs.as_ptr() as *mut *mut f64,
            imag: imag_ptrs.as_ptr() as *mut *mut f64,
            numQubits: 0,
        },
        dimension: __unsat_rerun_sym_000,
    };

    let _ = receiver.set(__unsat_rerun_sym_001, __unsat_rerun_sym_002, num_complex::Complex64::new(__unsat_rerun_sym_003, __unsat_rerun_sym_004));
}

