#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-rs-75-27-step2-core-rule-865-98fe3ffbec")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_rs_75_27_step2_core_rule_865_98fe3ffbec() {
    let mut __unsat_rerun_sym_000 = 1u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 2u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let data = [__unsat_rerun_sym_000, __unsat_rerun_sym_001];
    let window = BufferWindow::from_slice(&data);

    let start = data.as_ptr();
    let end = start.wrapping_add(__unsat_rerun_sym_002);

    let _ = window.get(start..end);
}

