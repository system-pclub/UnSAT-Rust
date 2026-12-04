#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-delaunay-delaunay-rs-77-22-step2-core-rule-861-dd0b4edb69")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_delaunay_delaunay_rs_77_22_step2_supplement_7_dd0b4edb69() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    let tri = crate::delaunay::triangle::DTriangle::abc(
        __unsat_rerun_sym_000,
        crate::delaunay::vertex::DVertex::new(__unsat_rerun_sym_001, i_overlay::i_float::point::IntPoint::new(__unsat_rerun_sym_002, __unsat_rerun_sym_003)),
        crate::delaunay::vertex::DVertex::new(__unsat_rerun_sym_004, i_overlay::i_float::point::IntPoint::new(__unsat_rerun_sym_005, __unsat_rerun_sym_006)),
        crate::delaunay::vertex::DVertex::new(__unsat_rerun_sym_007, i_overlay::i_float::point::IntPoint::new(__unsat_rerun_sym_008, __unsat_rerun_sym_009)),
    );

    let mut delaunay = crate::delaunay::delaunay::Delaunay {
        triangles: vec![tri],
    };

    delaunay.build();
}

