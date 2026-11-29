#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-binary-reader-rs-103-30-step2-core-rule-866-9a08689af7")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_binary_reader_rs_103_30_step2_core_rule_866_9a08689af7() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    struct ShortRead {
        data: &'static [u8],
        pos: std::cell::Cell<usize>,
    }

    impl std::io::Read for ShortRead {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            let pos = self.pos.get();
            if pos >= self.data.len() || out.is_empty() {
                return Ok(__unsat_rerun_sym_000);
            }
            let n = __unsat_rerun_sym_001.min(out.len()).min(self.data.len() - pos);
            out[..n].copy_from_slice(&self.data[pos..pos + n]);
            self.pos.set(pos + n);
            Ok(n)
        }
    }

    let backing = vec![0u8; 1].into_boxed_slice();
    let builder = crate::binary::reader::TokenReader::<()>::builder()
        .buffer(backing)
        .buffer_len(__unsat_rerun_sym_002);

    let reader = ShortRead {
        data: b"Z",
        pos: std::cell::Cell::new(__unsat_rerun_sym_003),
    };

    let mut tr = builder.build(reader);
    let _ = tr.read_bytes(__unsat_rerun_sym_004);
}

