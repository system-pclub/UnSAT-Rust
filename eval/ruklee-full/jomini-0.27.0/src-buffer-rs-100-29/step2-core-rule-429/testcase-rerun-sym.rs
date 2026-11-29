#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-rs-100-29-step2-core-rule-429-ae9ab3c197")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_rs_100_29_step2_core_rule_429_ae9ab3c197() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use std::io::Cursor;

    let data = [__unsat_rerun_sym_000; 1];
    let mut window = BufferWindow::from_slice(&data);

    window.start = data.as_ptr();
    window.end = data.as_ptr();
    window.buf = vec![0u8; 1].into_boxed_slice();
    window.prior_reads = __unsat_rerun_sym_001;

    let _ = window.fill_buf(Cursor::new(&b""[..]));
}

