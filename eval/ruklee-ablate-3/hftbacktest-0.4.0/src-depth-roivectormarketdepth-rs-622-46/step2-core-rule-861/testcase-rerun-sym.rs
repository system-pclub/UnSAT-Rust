#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-depth-roivectormarketdepth-rs-622-46-step2-core-rule-861-cd02bf7573")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_depth_roivectormarketdepth_rs_622_46_step2_core_rule_861_cd02bf7573() {
    let mut __unsat_rerun_sym_000 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 7.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    let mut __unsat_rerun_sym_010 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_010, "__unsat_rerun_sym_010");
    let mut __unsat_rerun_sym_011 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_011, "__unsat_rerun_sym_011");
    let mut __unsat_rerun_sym_012 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_012, "__unsat_rerun_sym_012");
    let mut __unsat_rerun_sym_013 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_013, "__unsat_rerun_sym_013");
    let mut __unsat_rerun_sym_014 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_014, "__unsat_rerun_sym_014");
    let mut __unsat_rerun_sym_015 = 2.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_015, "__unsat_rerun_sym_015");
    let mut __unsat_rerun_sym_016 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_016, "__unsat_rerun_sym_016");
    let mut __unsat_rerun_sym_017 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_017, "__unsat_rerun_sym_017");
    use crate::depth::L3MarketDepth;

    let mut depth = crate::depth::roivectormarketdepth::ROIVectorMarketDepth::new(__unsat_rerun_sym_000, __unsat_rerun_sym_001, __unsat_rerun_sym_002, __unsat_rerun_sym_003);

    depth.bid_depth = vec![__unsat_rerun_sym_004];
    depth.ask_depth = vec![];
    depth.roi_lb = __unsat_rerun_sym_005;
    depth.roi_ub = __unsat_rerun_sym_006;
    depth.tick_size = __unsat_rerun_sym_007;
    depth.lot_size = __unsat_rerun_sym_008;
    depth.best_bid_tick = __unsat_rerun_sym_009;
    depth.best_ask_tick = __unsat_rerun_sym_010;
    depth.low_bid_tick = __unsat_rerun_sym_011;
    depth.high_ask_tick = __unsat_rerun_sym_012;

    let order_id: crate::types::OrderId = __unsat_rerun_sym_013;
    depth.orders.insert(
        order_id,
        crate::depth::L3Order {
            order_id,
            side: crate::types::Side::Buy,
            price_tick: __unsat_rerun_sym_014,
            qty: __unsat_rerun_sym_015,
            timestamp: __unsat_rerun_sym_016,
        },
    );

    let _ = <crate::depth::roivectormarketdepth::ROIVectorMarketDepth as L3MarketDepth>::modify_order(
        &mut depth,
        order_id,
        0.0,
        3.0,
        __unsat_rerun_sym_017,
    );
}

