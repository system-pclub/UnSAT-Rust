#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-delaunay-delaunay-rs-84-46-step2-core-rule-854-9a0d743822")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_delaunay_delaunay_rs_84_46_step2_supplement_1_9a0d743822() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 10;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 11;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 12;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    let mut __unsat_rerun_sym_010 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_010, "__unsat_rerun_sym_010");
    let mut __unsat_rerun_sym_011 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_011, "__unsat_rerun_sym_011");
    let mut __unsat_rerun_sym_012 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_012, "__unsat_rerun_sym_012");
    let mut __unsat_rerun_sym_013 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_013, "__unsat_rerun_sym_013");
    let mut __unsat_rerun_sym_014 = 20;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_014, "__unsat_rerun_sym_014");
    let mut __unsat_rerun_sym_015 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_015, "__unsat_rerun_sym_015");
    let mut __unsat_rerun_sym_016 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_016, "__unsat_rerun_sym_016");
    let mut __unsat_rerun_sym_017 = 21;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_017, "__unsat_rerun_sym_017");
    let mut __unsat_rerun_sym_018 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_018, "__unsat_rerun_sym_018");
    let mut __unsat_rerun_sym_019 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_019, "__unsat_rerun_sym_019");
    let mut __unsat_rerun_sym_020 = 22;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_020, "__unsat_rerun_sym_020");
    let mut __unsat_rerun_sym_021 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_021, "__unsat_rerun_sym_021");
    let mut __unsat_rerun_sym_022 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_022, "__unsat_rerun_sym_022");
    let mut __unsat_rerun_sym_023 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_023, "__unsat_rerun_sym_023");
    let mut __unsat_rerun_sym_024 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_024, "__unsat_rerun_sym_024");
    let mut __unsat_rerun_sym_025 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_025, "__unsat_rerun_sym_025");
    use crate::delaunay::delaunay::Delaunay;
    use crate::delaunay::triangle::DTriangle;
    use crate::delaunay::vertex::DVertex;
    use i_overlay::i_float::point::IntPoint;

    let tri0 = DTriangle::abc_bc_ac_ab(
        __unsat_rerun_sym_000,
        DVertex::new(__unsat_rerun_sym_001, IntPoint::new(__unsat_rerun_sym_002, __unsat_rerun_sym_003)),
        DVertex::new(__unsat_rerun_sym_004, IntPoint::new(__unsat_rerun_sym_005, __unsat_rerun_sym_006)),
        DVertex::new(__unsat_rerun_sym_007, IntPoint::new(__unsat_rerun_sym_008, __unsat_rerun_sym_009)),
        __unsat_rerun_sym_010,
        __unsat_rerun_sym_011,
        __unsat_rerun_sym_012,
    );

    let tri1 = DTriangle::abc_bc_ac_ab(
        __unsat_rerun_sym_013,
        DVertex::new(__unsat_rerun_sym_014, IntPoint::new(__unsat_rerun_sym_015, __unsat_rerun_sym_016)),
        DVertex::new(__unsat_rerun_sym_017, IntPoint::new(__unsat_rerun_sym_018, __unsat_rerun_sym_019)),
        DVertex::new(__unsat_rerun_sym_020, IntPoint::new(__unsat_rerun_sym_021, __unsat_rerun_sym_022)),
        __unsat_rerun_sym_023,
        __unsat_rerun_sym_024,
        __unsat_rerun_sym_025,
    );

    let mut delaunay = Delaunay {
        triangles: vec![tri0, tri1],
    };

    delaunay.build();
}

