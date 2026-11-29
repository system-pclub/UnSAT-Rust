#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-rs-75-27-step2-core-rule-863-733165748a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_rs_75_27_step2_core_rule_863_733165748a() {
    let mut __unsat_rerun_sym_000 = 0x41u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0x42;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0x43;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0x44;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let backing = vec![__unsat_rerun_sym_000, __unsat_rerun_sym_001, __unsat_rerun_sym_002, __unsat_rerun_sym_003];
    let window = BufferWindow::from_slice(&backing);

    let start = backing.as_ptr();
    let end = start.wrapping_add(__unsat_rerun_sym_004);

    let _ = window.get(start..end);
}

