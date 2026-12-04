#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-rs-75-27-step2-core-rule-878-a5cea79f09")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_rs_75_27_step2_core_rule_878_a5cea79f09() {
    let mut __unsat_rerun_sym_000 = 4;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 4;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let backing = vec![1u8, 2, 3, 4].into_boxed_slice();
    let mut w = crate::buffer::BufferWindowBuilder::default()
        .buffer(backing)
        .buffer_len(__unsat_rerun_sym_000)
        .build();

    let p = w.buf.as_ptr();
    w.start = p;
    w.end = p.wrapping_add(__unsat_rerun_sym_001);
    w.prior_reads = __unsat_rerun_sym_002;

    let range = p.wrapping_add(__unsat_rerun_sym_003)..p.wrapping_add(1);
    let _ = w.get(range);
}

