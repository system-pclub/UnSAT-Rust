#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-268-14-step2-core-rule-617-1dec06f461")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_268_14_step2_core_rule_617_1dec06f461() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 9222202117752078330usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 2.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let real_row: Box<[f64; 1]> = Box::new([0.0]);
    let imag_row: Box<[f64; 1]> = Box::new([0.0]);

    let real_rows: Box<[*mut f64; 1]> = Box::new([real_row.as_ptr() as *mut f64]);
    let imag_rows: Box<[*mut f64; 1]> = Box::new([imag_row.as_ptr() as *mut f64]);

    let complex_matrix = quest_sys::ComplexMatrixN {
        real: real_rows.as_ptr() as *mut *mut f64,
        imag: imag_rows.as_ptr() as *mut *mut f64,
        numQubits: 0,
    };

    let mut receiver = crate::quest_bindings::ComplexMatrixN {
        complex_matrix,
        dimension: __unsat_rerun_sym_000,
    };

    let _ = receiver.set(__unsat_rerun_sym_001, __unsat_rerun_sym_002, num_complex::Complex64::new(__unsat_rerun_sym_003, __unsat_rerun_sym_004));
}

