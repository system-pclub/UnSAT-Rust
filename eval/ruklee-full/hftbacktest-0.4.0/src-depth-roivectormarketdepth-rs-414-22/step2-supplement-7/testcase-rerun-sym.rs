#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-depth-roivectormarketdepth-rs-414-22-step2-supplement-7-a7ee0f4e13")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_depth_roivectormarketdepth_rs_414_22_step2_supplement_7_a7ee0f4e13() {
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
    let mut md = crate::depth::ROIVectorMarketDepth {
        tick_size: __unsat_rerun_sym_000,
        lot_size: __unsat_rerun_sym_001,
        timestamp: __unsat_rerun_sym_002,
        ask_depth: Vec::new(),
        bid_depth: Vec::new(),
        best_bid_tick: crate::depth::INVALID_MIN,
        best_ask_tick: crate::depth::INVALID_MAX,
        low_bid_tick: crate::depth::INVALID_MAX,
        high_ask_tick: crate::depth::INVALID_MIN,
        roi_ub: __unsat_rerun_sym_003,
        roi_lb: __unsat_rerun_sym_004,
        orders: HashMap::new(),
    };

    let data = crate::backtest::data::Data::<crate::types::Event>::empty();
    md.apply_snapshot(&data);
}

