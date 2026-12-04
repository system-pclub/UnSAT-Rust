#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-271-14-step2-core-rule-618-385e4af108")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_271_14_step2_core_rule_618_385e4af108() {
    let mut __unsat_rerun_sym_000 = 0.0f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0.0f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 2.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut real_row = vec![__unsat_rerun_sym_000];
    let mut imag_row = vec![__unsat_rerun_sym_001];

    let real_ptr = real_row.as_mut_ptr();
    let imag_ptr = imag_row.as_mut_ptr();

    let cm = quest_sys::ComplexMatrixN {
        numQubits: 0,
        real: &real_ptr as *const *mut f64 as *mut *mut f64,
        imag: &imag_ptr as *const *mut f64 as *mut *mut f64,
    };

    let mut receiver = crate::quest_bindings::ComplexMatrixN {
        complex_matrix: cm,
        dimension: usize::MAX,
    };

    let _ = receiver.set(__unsat_rerun_sym_002, __unsat_rerun_sym_003, num_complex::Complex64::new(__unsat_rerun_sym_004, __unsat_rerun_sym_005));
}

