#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-rs-75-27-step2-core-rule-879-84c5a282e7")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_rs_75_27_step2_core_rule_860_84c5a282e7() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let backing = vec![0u8; 1].into_boxed_slice();
    let start = backing.as_ptr();
    let end = start.wrapping_add(__unsat_rerun_sym_000);

    let window = crate::buffer::BufferWindowBuilder::default()
        .buffer(backing)
        .buffer_len(__unsat_rerun_sym_001)
        .build();

    let range = start..end;
    let _ = window.get(range);
}

