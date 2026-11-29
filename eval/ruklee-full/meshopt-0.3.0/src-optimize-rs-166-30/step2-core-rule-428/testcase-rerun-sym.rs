#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-optimize-rs-166-30-step2-core-rule-428-b08e6edea9")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_optimize_rs_166_30_step2_core_rule_428_b08e6edea9() {
    let mut __unsat_rerun_sym_000 = 7;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 11;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 13;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0u8;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 16;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 255;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 1.05;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let indices: &mut [u32] = &mut [__unsat_rerun_sym_000, __unsat_rerun_sym_001, __unsat_rerun_sym_002];

    let backing: Vec<u8> = vec![__unsat_rerun_sym_003; __unsat_rerun_sym_004];
    let vertices = VertexDataAdapter {
        reader: std::io::Cursor::new(&backing),
        vertex_count: __unsat_rerun_sym_005,
        vertex_stride: __unsat_rerun_sym_006,
        position_offset: __unsat_rerun_sym_007,
    };

    let _ = crate::optimize::optimize_overdraw_in_place(indices, &vertices, __unsat_rerun_sym_008);
}

