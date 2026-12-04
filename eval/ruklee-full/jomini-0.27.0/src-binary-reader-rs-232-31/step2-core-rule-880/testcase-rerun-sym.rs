#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-binary-reader-rs-232-31-step2-core-rule-880-49f5758090")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_binary_reader_rs_232_31_step2_core_rule_880_49f5758090() {
    let mut __unsat_rerun_sym_000 = 0x01;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0x00;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let data: &'static [u8] = &*Box::leak(Box::new([__unsat_rerun_sym_000, __unsat_rerun_sym_001]));
    let reader = crate::binary::TokenReader::from_slice(data);

    let mut builder = crate::binary::TokenReader::builder();
    builder = builder.buffer_len(__unsat_rerun_sym_002);
    let mut reader = builder.build(reader.into_parts().1);

    let _ = reader.next();
}

