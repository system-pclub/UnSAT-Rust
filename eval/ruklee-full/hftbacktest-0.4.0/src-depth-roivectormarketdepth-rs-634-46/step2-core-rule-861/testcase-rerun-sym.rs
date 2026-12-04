#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-depth-roivectormarketdepth-rs-634-46-step2-core-rule-861-49fa4e67f8")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_depth_roivectormarketdepth_rs_634_46_step2_supplement_7_49fa4e67f8() {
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
    let mut __unsat_rerun_sym_007 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    let mut __unsat_rerun_sym_010 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_010, "__unsat_rerun_sym_010");
    let mut __unsat_rerun_sym_011 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_011, "__unsat_rerun_sym_011");
    let mut __unsat_rerun_sym_012 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_012, "__unsat_rerun_sym_012");
    let mut __unsat_rerun_sym_013 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_013, "__unsat_rerun_sym_013");
    let mut __unsat_rerun_sym_014 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_014, "__unsat_rerun_sym_014");
    let mut __unsat_rerun_sym_015 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_015, "__unsat_rerun_sym_015");
    let mut __unsat_rerun_sym_016 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_016, "__unsat_rerun_sym_016");
    let mut __unsat_rerun_sym_017 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_017, "__unsat_rerun_sym_017");
    let mut __unsat_rerun_sym_018 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_018, "__unsat_rerun_sym_018");
    let mut __unsat_rerun_sym_019 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_019, "__unsat_rerun_sym_019");
    let mut __unsat_rerun_sym_020 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_020, "__unsat_rerun_sym_020");
    let mut __unsat_rerun_sym_021 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_021, "__unsat_rerun_sym_021");
    let mut __unsat_rerun_sym_022 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_022, "__unsat_rerun_sym_022");
    use std::collections::HashMap;

    let mut depth = crate::depth::roivectormarketdepth::ROIVectorMarketDepth {
        tick_size: __unsat_rerun_sym_000,
        lot_size: __unsat_rerun_sym_001,
        timestamp: __unsat_rerun_sym_002,
        ask_depth: Vec::new(),
        bid_depth: Vec::new(),
        best_bid_tick: __unsat_rerun_sym_003,
        best_ask_tick: __unsat_rerun_sym_004,
        low_bid_tick: __unsat_rerun_sym_005,
        high_ask_tick: __unsat_rerun_sym_006,
        roi_ub: i64::MAX,
        roi_lb: i64::MIN,
        orders: HashMap::new(),
    };

    depth.ask_depth = vec![__unsat_rerun_sym_007];
    depth.bid_depth = Vec::new();
    depth.roi_lb = __unsat_rerun_sym_008;
    depth.roi_ub = __unsat_rerun_sym_009;
    depth.tick_size = __unsat_rerun_sym_010;
    depth.lot_size = __unsat_rerun_sym_011;
    depth.best_ask_tick = __unsat_rerun_sym_012;
    depth.best_bid_tick = __unsat_rerun_sym_013;
    depth.low_bid_tick = __unsat_rerun_sym_014;
    depth.high_ask_tick = __unsat_rerun_sym_015;

    depth.orders.insert(
        __unsat_rerun_sym_016,
        crate::depth::L3Order {
            order_id: __unsat_rerun_sym_017,
            side: crate::types::Side::Sell,
            price_tick: __unsat_rerun_sym_018,
            qty: __unsat_rerun_sym_019,
            timestamp: __unsat_rerun_sym_020,
        },
    );

    let _ = <crate::depth::roivectormarketdepth::ROIVectorMarketDepth as crate::depth::L3MarketDepth>::modify_order(
        &mut depth,
        __unsat_rerun_sym_021,
        0.0,
        0.0,
        __unsat_rerun_sym_022,
    );
}

