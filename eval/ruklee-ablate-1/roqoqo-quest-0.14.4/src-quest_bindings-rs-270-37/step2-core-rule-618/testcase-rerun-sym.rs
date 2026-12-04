#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-270-37-step2-core-rule-618-dfc6f71538")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_270_37_step2_core_rule_618_dfc6f71538() {
    let mut __unsat_rerun_sym_000 = 0.0f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0.0f64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 14461950103512686104.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 11950195550039647830.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut real_row0 = [__unsat_rerun_sym_000];
    let mut imag_row0 = [__unsat_rerun_sym_001];

    let mut receiver = crate::quest_bindings::ComplexMatrixN {
        complex_matrix: quest_sys::ComplexMatrixN {
            numQubits: 0,
            real: [real_row0.as_mut_ptr()].as_mut_ptr(),
            imag: [imag_row0.as_mut_ptr()].as_mut_ptr(),
        },
        dimension: __unsat_rerun_sym_002,
    };

    let _ = receiver.set(__unsat_rerun_sym_003, __unsat_rerun_sym_004, num_complex::Complex64::new(__unsat_rerun_sym_005, __unsat_rerun_sym_006));
}

