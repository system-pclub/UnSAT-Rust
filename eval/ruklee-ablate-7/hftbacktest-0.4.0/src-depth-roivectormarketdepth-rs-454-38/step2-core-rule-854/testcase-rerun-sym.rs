#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-depth-roivectormarketdepth-rs-454-38-step2-core-rule-854-004a76c467")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_depth_roivectormarketdepth_rs_454_38_step2_core_rule_854_004a76c467() {
    let mut __unsat_rerun_sym_000 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    let mut __unsat_rerun_sym_010 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_010, "__unsat_rerun_sym_010");
    let mut __unsat_rerun_sym_011 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_011, "__unsat_rerun_sym_011");
    let mut __unsat_rerun_sym_012 = 1.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_012, "__unsat_rerun_sym_012");
    let mut __unsat_rerun_sym_013 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_013, "__unsat_rerun_sym_013");
    let mut md = ROIVectorMarketDepth::new(__unsat_rerun_sym_000, __unsat_rerun_sym_001, __unsat_rerun_sym_002, __unsat_rerun_sym_003);

    md.ask_depth = Vec::new();
    md.bid_depth = Vec::new();
    md.best_bid_tick = __unsat_rerun_sym_004;
    md.best_ask_tick = __unsat_rerun_sym_005;
    md.low_bid_tick = __unsat_rerun_sym_006;
    md.high_ask_tick = __unsat_rerun_sym_007;
    md.roi_lb = __unsat_rerun_sym_008;
    md.roi_ub = __unsat_rerun_sym_009;

    let _ = <ROIVectorMarketDepth as L3MarketDepth>::add_buy_order(&mut md, __unsat_rerun_sym_010, __unsat_rerun_sym_011, __unsat_rerun_sym_012, __unsat_rerun_sym_013);
}

