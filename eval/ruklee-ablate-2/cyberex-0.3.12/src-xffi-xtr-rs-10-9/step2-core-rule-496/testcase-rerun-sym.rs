#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-xffi-xtr-rs-10-9-step2-core-rule-496-f0689dad55")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_xffi_xtr_rs_10_9_step2_core_rule_496_f0689dad55() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 2usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut backing = [__unsat_rerun_sym_000; 8];
    let buf = backing.as_mut_ptr();

    let s = "ABCDEFGHIJKLMNOP"; // len = 16
    let buf_max = __unsat_rerun_sym_001; // len = min(1, 16) = 1, so src/dst overlap on the same backing

    crate::xffi::xtr::string_to_buffer(s, buf, buf_max);
}

