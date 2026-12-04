#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-520-30-step2-core-rule-878-f3833fa9c0")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_520_30_step2_core_rule_878_f3833fa9c0() {
    let mut __unsat_rerun_sym_000 = 0xFF00_0000usize;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use std::io::Cursor;

    let data = b"abc";
    let cursor = Cursor::new(&data[..]);
    let mut reader = crate::text::reader::TokenReader::new(cursor);

    let _ = reader.read_bytes(__unsat_rerun_sym_000);
}

