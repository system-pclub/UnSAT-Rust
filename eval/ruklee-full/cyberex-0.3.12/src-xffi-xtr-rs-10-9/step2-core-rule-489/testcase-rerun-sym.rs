#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-xffi-xtr-rs-10-9-step2-core-rule-489-72cea2c85c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_xffi_xtr_rs_10_9_step2_core_rule_489_72cea2c85c() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 2usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let s = "A";
    let mut backing = [__unsat_rerun_sym_000; 1];
    let buf = backing.as_mut_ptr();
    let buf_max = __unsat_rerun_sym_001;
    crate::xffi::xtr::string_to_buffer(s, buf, buf_max);
}

