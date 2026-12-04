#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-rs-100-29-step2-core-rule-432-a55958b849")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_rs_100_29_step2_core_rule_432_a55958b849() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use std::io::Cursor;

    let data = [__unsat_rerun_sym_000; 1];
    let mut window = BufferWindow::from_slice(&data);

    window.start = window.buf.as_ptr();
    window.end = window.buf.as_ptr();

    let mut reader = Cursor::new(&b"Z"[..]);
    let _ = window.fill_buf(&mut reader);
}

