#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-xffi-sto-rs-17-14-step2-supplement-14-0dd1377119")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_xffi_sto_rs_17_14_step2_supplement_14_0dd1377119() {
    let mut __unsat_rerun_sym_000 = b'A';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let bytes: [u8; 2] = [__unsat_rerun_sym_000, __unsat_rerun_sym_001];
    let ptr = bytes.as_ptr() as *const std::os::raw::c_char;
    let s = crate::xffi::sto::cchar_to_string(ptr);
    let _ = s;
}

