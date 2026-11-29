#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-quest-bindings-rs-270-37-step2-core-rule-616-440abf2f9b")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_quest_bindings_rs_270_37_step2_core_rule_616_440abf2f9b() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let backing: Box<[*mut f64; 1]> = Box::new([std::ptr::null_mut()]);
    let complex_matrix = quest_sys::ComplexMatrixN {
        real: std::ptr::null_mut(),
        imag: Box::into_raw(backing) as *mut *mut f64,
        numQubits: 0,
    };
    let mut receiver = ComplexMatrixN {
        complex_matrix,
        dimension: usize::MAX,
    };
    let _ = receiver.set(__unsat_rerun_sym_000, __unsat_rerun_sym_001, Complex64::new(__unsat_rerun_sym_002, __unsat_rerun_sym_003));
}

