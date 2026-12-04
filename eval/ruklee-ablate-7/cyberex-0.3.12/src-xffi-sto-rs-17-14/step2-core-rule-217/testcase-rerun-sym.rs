#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-xffi-sto-rs-17-14-step2-core-rule-217-0e9b297f39")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_xffi_sto_rs_17_14_step2_core_rule_217_0e9b297f39() {
    let mut __unsat_rerun_sym_000 = b'A';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = b'B';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = b'C';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let bytes = [__unsat_rerun_sym_000, __unsat_rerun_sym_001, __unsat_rerun_sym_002];
    let ptr = bytes.as_ptr() as *const std::os::raw::c_char;
    let _ = crate::xffi::sto::cchar_to_string(ptr);
}

