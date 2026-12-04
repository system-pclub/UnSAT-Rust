#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-751-24-read-unaligned-step2-core-rule-453-0c9341b2dc")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_751_24_read_unaligned_step2_core_rule_446_0c9341b2dc() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0x0102_0304_0506_0708u64;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = b'x';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut backing = vec![__unsat_rerun_sym_000; __unsat_rerun_sym_001];
    backing[0..8].copy_from_slice(&__unsat_rerun_sym_002.to_le_bytes());
    backing[__unsat_rerun_sym_003] = __unsat_rerun_sym_004;

    let reader = crate::text::reader::TokenReader::from_slice(&backing[..]);
    let mut reader = reader;

    let _ = reader.read();
}

