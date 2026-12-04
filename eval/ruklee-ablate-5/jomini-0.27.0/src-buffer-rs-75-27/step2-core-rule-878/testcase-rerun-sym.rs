#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-rs-75-27-step2-core-rule-878-88bafb47ac")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_rs_75_27_step2_core_rule_859_88bafb47ac() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let data = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    let window = crate::buffer::BufferWindow::from_slice(&data);

    let p = data.as_ptr();
    let range = p..p;

    let _ = window.get(range);
}

