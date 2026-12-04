#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-depth-roivectormarketdepth-rs-291-42-step2-core-rule-854-35a94ae691")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_depth_roivectormarketdepth_rs_291_42_step2_core_rule_854_35a94ae691() {
    let mut __unsat_rerun_sym_000 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut depth = crate::depth::roivectormarketdepth::ROIVectorMarketDepth {
        tick_size: __unsat_rerun_sym_000,
        lot_size: __unsat_rerun_sym_001,
        timestamp: __unsat_rerun_sym_002,
        ask_depth: vec![__unsat_rerun_sym_003],
        bid_depth: vec![],
        best_bid_tick: crate::depth::INVALID_MIN,
        best_ask_tick: __unsat_rerun_sym_004,
        low_bid_tick: crate::depth::INVALID_MAX,
        high_ask_tick: __unsat_rerun_sym_005,
        roi_ub: __unsat_rerun_sym_006,
        roi_lb: __unsat_rerun_sym_007,
        orders: std::collections::HashMap::new(),
    };

    <crate::depth::roivectormarketdepth::ROIVectorMarketDepth as crate::depth::L2MarketDepth>::clear_depth(
        &mut depth,
        crate::prelude::Side::Sell,
        0.0,
    );
}

