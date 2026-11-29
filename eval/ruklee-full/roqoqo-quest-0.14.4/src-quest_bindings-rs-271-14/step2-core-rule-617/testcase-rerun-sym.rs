#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-271-14-step2-core-rule-617-0f1c68dae9")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_271_14_step2_core_rule_617_0f1c68dae9() {
    let mut __unsat_rerun_sym_000 = 1usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0.0f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0.0f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 9223372036854775912usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let dim = __unsat_rerun_sym_000;
    let mut real_buf = vec![__unsat_rerun_sym_001; __unsat_rerun_sym_002];
    let mut imag_buf = vec![__unsat_rerun_sym_003; __unsat_rerun_sym_004];

    let mut real_rows: Vec<*mut f64> = vec![real_buf.as_mut_ptr()];
    let mut imag_rows: Vec<*mut f64> = vec![imag_buf.as_mut_ptr()];

    let mut m = crate::quest_bindings::ComplexMatrixN {
        complex_matrix: quest_sys::ComplexMatrixN {
            numQubits: 0,
            real: real_rows.as_mut_ptr(),
            imag: imag_rows.as_mut_ptr(),
        },
        dimension: dim,
    };

    let _ = m.set(__unsat_rerun_sym_005, __unsat_rerun_sym_006, Complex64::new(__unsat_rerun_sym_007, __unsat_rerun_sym_008));
}

