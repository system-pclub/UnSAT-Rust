#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-rs-52-18-step2-core-rule-879-6377e71367")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_rs_52_18_step2_core_rule_879_6377e71367() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = vec![0u8; 1].into_boxed_slice();
    let p = backing.as_ptr();

    let mut window = BufferWindow::from_slice(&backing);
    window.start = p;
    window.end = p.wrapping_add(__unsat_rerun_sym_000);

    let _ = window.window();
}

