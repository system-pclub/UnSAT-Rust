#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-rs-106-37-step2-core-rule-432-65f700cf03")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_rs_106_37_step2_core_rule_432_65f700cf03() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 65_280;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    use std::io::{Cursor, Read};

    let data = [__unsat_rerun_sym_000; 1];
    let mut window = BufferWindow::from_slice(&data);

    window.start = window.buf.as_ptr();
    window.end = window.buf.as_ptr();

    let _ = window.fill_buf(Cursor::new(vec![__unsat_rerun_sym_001; __unsat_rerun_sym_002]));
}

