#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-rs-75-27-step2-core-rule-880-3704b03b0c")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_rs_75_27_step2_core_rule_861_3704b03b0c() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let backing = vec![0u8; 1].into_boxed_slice();
    let ptr = backing.as_ptr();

    let window = crate::buffer::BufferWindowBuilder::default()
        .buffer(backing)
        .buffer_len(__unsat_rerun_sym_000)
        .build();

    let range = ptr..ptr;
    let _ = window.get(range);
}

