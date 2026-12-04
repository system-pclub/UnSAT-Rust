#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-buffer-immutable-rs-114-18-step2-core-rule-855-1db3a4a661")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_buffer_immutable_rs_114_18_step2_core_rule_855_1db3a4a661() {
    let mut __unsat_rerun_sym_000 = 11u16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 7u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let data = vec![(__unsat_rerun_sym_000, __unsat_rerun_sym_001)];
    let bytes: crate::buffer::Bytes<(u16, u8)> = data.into();
    let buf = crate::buffer::immutable::Buffer::from_bytes(bytes);

    let _ = buf.as_slice();
}

