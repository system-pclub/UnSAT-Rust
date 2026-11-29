#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-utilities-rs-188-34-step2-core-rule-428-8b03b04227")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_utilities_rs_188_34_step2_core_rule_428_8b03b04227() {
    let mut __unsat_rerun_sym_000 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 255;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let backing = [__unsat_rerun_sym_000; 16];
    let adapter = crate::utilities::VertexDataAdapter {
        reader: std::io::Cursor::new(&backing[..]),
        vertex_count: __unsat_rerun_sym_001,
        vertex_stride: __unsat_rerun_sym_002,
        position_offset: __unsat_rerun_sym_003,
    };

    let p = adapter.pos_ptr();
    let _ = p;
}

