#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-depth-roivectormarketdepth-rs-147-38-step2-core-rule-854-ce7701bbcd")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_depth_roivectormarketdepth_rs_147_38_step2_supplement_1_ce7701bbcd() {
    let mut __unsat_rerun_sym_000 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    let mut __unsat_rerun_sym_010 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_010, "__unsat_rerun_sym_010");
    let mut __unsat_rerun_sym_011 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_011, "__unsat_rerun_sym_011");
    use crate::depth::{L2MarketDepth, ROIVectorMarketDepth, INVALID_MAX, INVALID_MIN};

    let mut md = ROIVectorMarketDepth {
        tick_size: __unsat_rerun_sym_000,
        lot_size: __unsat_rerun_sym_001,
        timestamp: __unsat_rerun_sym_002,
        ask_depth: vec![__unsat_rerun_sym_003],
        bid_depth: vec![__unsat_rerun_sym_004],
        best_bid_tick: __unsat_rerun_sym_005,
        best_ask_tick: INVALID_MAX,
        low_bid_tick: __unsat_rerun_sym_006,
        high_ask_tick: INVALID_MIN,
        roi_ub: __unsat_rerun_sym_007,
        roi_lb: __unsat_rerun_sym_008,
        orders: std::collections::HashMap::new(),
    };

    let _ = <ROIVectorMarketDepth as L2MarketDepth>::update_bid_depth(&mut md, __unsat_rerun_sym_009, __unsat_rerun_sym_010, __unsat_rerun_sym_011);
}

