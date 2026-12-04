#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-immutable-rs-113-13-step2-core-rule-855-04b8dfa608")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_immutable_rs_113_13_step2_core_rule_855_04b8dfa608() {
    let mut __unsat_rerun_sym_000 = 11u16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 7u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let data = vec![(__unsat_rerun_sym_000, __unsat_rerun_sym_001)];
    let mut buf = crate::buffer::immutable::Buffer::<(u16, u8)>::from(data);

    let _ = buf.as_slice();

    let _ = crate::buffer::immutable::Buffer::<(u16, u8)>::from(Vec::new());
}

