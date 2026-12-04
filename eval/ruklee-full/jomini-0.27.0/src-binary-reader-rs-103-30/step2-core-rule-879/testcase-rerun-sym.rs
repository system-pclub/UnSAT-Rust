#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-binary-reader-rs-103-30-step2-core-rule-879-0507c34b06")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_binary_reader_rs_103_30_step2_core_rule_879_0507c34b06() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    use std::io::Cursor;

    let data: &'static [u8] = b"";
    let reader = Cursor::new(data);

    let mut tr = crate::binary::TokenReader::new(reader);

    let _ = tr.read_bytes(__unsat_rerun_sym_000);
}

