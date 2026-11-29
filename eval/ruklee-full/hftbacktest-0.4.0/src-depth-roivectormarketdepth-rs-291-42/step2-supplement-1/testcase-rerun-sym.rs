#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-depth-roivectormarketdepth-rs-291-42-step2-supplement-1-cc5b021ecb")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_depth_roivectormarketdepth_rs_291_42_step2_supplement_1_cc5b021ecb() {
    let mut __unsat_rerun_sym_000 = 0.1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0.001;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut depth = ROIVectorMarketDepth::new(__unsat_rerun_sym_000, __unsat_rerun_sym_001, __unsat_rerun_sym_002, __unsat_rerun_sym_003);

    depth.ask_depth = Vec::new();
    depth.best_ask_tick = __unsat_rerun_sym_004;
    depth.high_ask_tick = __unsat_rerun_sym_005;
    depth.roi_lb = -__unsat_rerun_sym_006;

    <ROIVectorMarketDepth as L2MarketDepth>::clear_depth(&mut depth, Side::Sell, __unsat_rerun_sym_007);
}

