#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-depth-roivectormarketdepth-rs-576-46-step2-core-rule-861-1f1e70072d")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_depth_roivectormarketdepth_rs_576_46_step2_core_rule_861_1f1e70072d() {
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
    let mut __unsat_rerun_sym_005 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    let mut __unsat_rerun_sym_010 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_010, "__unsat_rerun_sym_010");
    let mut __unsat_rerun_sym_011 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_011, "__unsat_rerun_sym_011");
    let mut __unsat_rerun_sym_012 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_012, "__unsat_rerun_sym_012");
    let mut __unsat_rerun_sym_013 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_013, "__unsat_rerun_sym_013");
    let mut __unsat_rerun_sym_014 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_014, "__unsat_rerun_sym_014");
    use std::collections::HashMap;

    let mut depth = crate::depth::ROIVectorMarketDepth {
        tick_size: __unsat_rerun_sym_000,
        lot_size: __unsat_rerun_sym_001,
        timestamp: __unsat_rerun_sym_002,
        ask_depth: Vec::new(),
        bid_depth: Vec::new(),
        best_bid_tick: __unsat_rerun_sym_003,
        best_ask_tick: __unsat_rerun_sym_004,
        low_bid_tick: i64::MIN,
        high_ask_tick: i64::MAX,
        roi_ub: i64::MAX,
        roi_lb: i64::MIN,
        orders: HashMap::new(),
    };

    depth.bid_depth = vec![__unsat_rerun_sym_005];
    depth.roi_lb = i64::MIN;
    depth.roi_ub = i64::MAX;
    depth.tick_size = __unsat_rerun_sym_006;
    depth.lot_size = __unsat_rerun_sym_007;

    depth.orders.insert(
        __unsat_rerun_sym_008,
        crate::depth::L3Order {
            order_id: __unsat_rerun_sym_009,
            side: crate::types::Side::Buy,
            price_tick: __unsat_rerun_sym_010,
            qty: __unsat_rerun_sym_011,
            timestamp: __unsat_rerun_sym_012,
        },
    );

    let _ = <crate::depth::ROIVectorMarketDepth as crate::depth::L3MarketDepth>::modify_order(
        &mut depth,
        __unsat_rerun_sym_013,
        0.0,
        0.0,
        __unsat_rerun_sym_014,
    );
}

