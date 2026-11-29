#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-267-37-step2-core-rule-616-20d1214f20")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_267_37_step2_core_rule_616_20d1214f20() {
    let mut __unsat_rerun_sym_000 = 0.0_f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0.0_f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1_048_574;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 2.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut real_row0 = [__unsat_rerun_sym_000; 1];
    let mut imag_row0 = [__unsat_rerun_sym_001; 1];

    let real_rows: [*mut f64; 1] = [real_row0.as_mut_ptr()];
    let imag_rows: [*mut f64; 1] = [imag_row0.as_mut_ptr()];

    let mut matrix = crate::quest_bindings::ComplexMatrixN {
        complex_matrix: quest_sys::ComplexMatrixN {
            numQubits: 1,
            real: real_rows.as_ptr() as *mut *mut f64,
            imag: imag_rows.as_ptr() as *mut *mut f64,
        },
        dimension: __unsat_rerun_sym_002,
    };

    let _ = matrix.set(__unsat_rerun_sym_003, __unsat_rerun_sym_004, Complex64::new(__unsat_rerun_sym_005, __unsat_rerun_sym_006));
}

