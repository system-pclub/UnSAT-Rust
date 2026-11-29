#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-520-30-step2-core-rule-865-88d59c5bcd")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_520_30_step2_core_rule_865_88d59c5bcd() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = b'X';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    struct ShortRead;

    impl std::io::Read for ShortRead {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            if !out.is_empty() {
                out[__unsat_rerun_sym_000] = __unsat_rerun_sym_001;
                Ok(__unsat_rerun_sym_002)
            } else {
                Ok(__unsat_rerun_sym_003)
            }
        }
    }

    let buf = vec![b'A'].into_boxed_slice();
    let builder = crate::text::reader::TokenReader::<()>::builder()
        .buffer(buf)
        .buffer_len(__unsat_rerun_sym_004);
    let mut reader = builder.build(ShortRead);

    let _ = reader.read_bytes(__unsat_rerun_sym_005);
}

