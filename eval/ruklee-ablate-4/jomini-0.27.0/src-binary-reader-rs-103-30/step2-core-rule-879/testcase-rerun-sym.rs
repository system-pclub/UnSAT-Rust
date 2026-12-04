#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-binary-reader-rs-103-30-step2-core-rule-879-ff1e28951a")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_binary_reader_rs_103_30_step2_core_rule_860_ff1e28951a() {
    let mut __unsat_rerun_sym_000 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = true;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    use std::io::Read;

    struct ShortRead {
        data: &'static [u8],
        pos: usize,
        first: bool,
    }

    impl Read for ShortRead {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            if self.first {
                self.first = __unsat_rerun_sym_000;
                let n = self.data.len().min(out.len());
                out[..n].copy_from_slice(&self.data[..n]);
                self.pos += n;
                Ok(n)
            } else {
                Ok(__unsat_rerun_sym_001)
            }
        }
    }

    let backing = Box::new([0u8; 8]);
    let buf = crate::buffer::BufferWindowBuilder::default()
        .buffer(backing)
        .buffer_len(__unsat_rerun_sym_002)
        .build();

    let reader = ShortRead {
        data: b"AB",
        pos: __unsat_rerun_sym_003,
        first: __unsat_rerun_sym_004,
    };

    let mut tr = crate::binary::reader::TokenReader { reader, buf };

    let _ = tr.read_bytes(__unsat_rerun_sym_005);
}

