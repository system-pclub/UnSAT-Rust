#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-270-37-step2-core-rule-617-0224967cd5")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_270_37_step2_core_rule_617_0224967cd5() {
    let mut __unsat_rerun_sym_000 = 0.0f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0.0f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 8139974851495460864.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut real_rows: [*mut f64; 1] = [std::ptr::null_mut()];
    let mut imag_rows: [*mut f64; 1] = [std::ptr::null_mut()];

    let mut real_cell = Box::new(__unsat_rerun_sym_000);
    let mut imag_cell = Box::new(__unsat_rerun_sym_001);

    real_rows[__unsat_rerun_sym_002] = (&mut *real_cell) as *mut f64;
    imag_rows[__unsat_rerun_sym_003] = (&mut *imag_cell) as *mut f64;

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

