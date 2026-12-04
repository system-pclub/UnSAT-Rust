#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-binary-reader-rs-103-30-step2-core-rule-880-3c0a57db66")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_binary_reader_rs_103_30_step2_core_rule_861_3c0a57db66() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    use std::cell::Cell;
    use std::io::{self, Read};

    struct ShortRead {
        data: &'static [u8],
        pos: Cell<usize>,
    }

    impl Read for ShortRead {
        fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
            let pos = self.pos.get();
            if pos >= self.data.len() {
                return Ok(__unsat_rerun_sym_000);
            }
            let n = (self.data.len() - pos).min(out.len());
            out[..n].copy_from_slice(&self.data[pos..pos + n]);
            self.pos.set(pos + n);
            Ok(n)
        }
    }

    let backing: &'static [u8] = Box::leak(vec![0u8; 1].into_boxed_slice());
    let reader = ShortRead {
        data: backing,
        pos: Cell::new(__unsat_rerun_sym_001),
    };

    let mut tr = crate::binary::TokenReader::builder()
        .buffer_len(__unsat_rerun_sym_002)
        .build(reader);

    let _ = tr.read_bytes(__unsat_rerun_sym_003);
}

