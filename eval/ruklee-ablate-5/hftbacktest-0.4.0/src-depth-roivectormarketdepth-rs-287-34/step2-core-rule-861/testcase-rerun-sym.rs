#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-depth-roivectormarketdepth-rs-287-34-step2-core-rule-861-8134fe764b")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_depth_roivectormarketdepth_rs_287_34_step2_supplement_7_8134fe764b() {
    let mut __unsat_rerun_sym_000 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 7.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    use crate::depth::{L2MarketDepth, ROIVectorMarketDepth};
    use crate::prelude::Side;
    use std::collections::HashMap;

    let mut depth = ROIVectorMarketDepth {
        tick_size: __unsat_rerun_sym_000,
        lot_size: __unsat_rerun_sym_001,
        timestamp: __unsat_rerun_sym_002,
        ask_depth: vec![__unsat_rerun_sym_003],
        bid_depth: vec![],
        best_bid_tick: crate::depth::INVALID_MIN,
        best_ask_tick: __unsat_rerun_sym_004,
        low_bid_tick: crate::depth::INVALID_MAX,
        high_ask_tick: crate::depth::INVALID_MIN,
        roi_ub: __unsat_rerun_sym_005,
        roi_lb: __unsat_rerun_sym_006,
        orders: HashMap::new(),
    };

    <ROIVectorMarketDepth as L2MarketDepth>::clear_depth(&mut depth, Side::Sell, __unsat_rerun_sym_007);
}

