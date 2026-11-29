#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-depth-roivectormarketdepth-rs-421-22-step2-supplement-7-1aa261cd18")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_depth_roivectormarketdepth_rs_421_22_step2_supplement_7_1aa261cd18() {
    let mut __unsat_rerun_sym_000 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut md = crate::depth::ROIVectorMarketDepth {
        tick_size: __unsat_rerun_sym_000,
        lot_size: __unsat_rerun_sym_001,
        timestamp: __unsat_rerun_sym_002,
        ask_depth: Vec::new(),
        bid_depth: Vec::new(),
        best_bid_tick: __unsat_rerun_sym_003,
        best_ask_tick: __unsat_rerun_sym_004,
        low_bid_tick: __unsat_rerun_sym_005,
        high_ask_tick: __unsat_rerun_sym_006,
        roi_ub: __unsat_rerun_sym_007,
        roi_lb: __unsat_rerun_sym_008,
        orders: std::collections::HashMap::new(),
    };

    let data = crate::backtest::data::Data::<crate::types::Event>::empty();
    <crate::depth::ROIVectorMarketDepth as crate::depth::ApplySnapshot>::apply_snapshot(
        &mut md,
        &data,
    );
}

