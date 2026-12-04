#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-text-reader-rs-520-30-step2-core-rule-880-c981cf3f6a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_text_reader_rs_520_30_step2_core_rule_880_c981cf3f6a() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    struct ShortReader {
        data: &'static [u8],
        pos: usize,
    }

    impl std::io::Read for ShortReader {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            if self.pos >= self.data.len() || out.is_empty() {
                return Ok(__unsat_rerun_sym_000);
            }
            let n = __unsat_rerun_sym_001.min(out.len()).min(self.data.len() - self.pos);
            out[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    let backing = Box::new([0u8; 1]);
    let mut reader = crate::text::reader::TokenReaderBuilder::default()
        .buffer(backing)
        .buffer_len(__unsat_rerun_sym_002)
        .build(ShortReader { data: b"Z", pos: __unsat_rerun_sym_003 });

    let _ = reader.read_bytes(__unsat_rerun_sym_004);
}

