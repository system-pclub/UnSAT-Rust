#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-depth-roivectormarketdepth-rs-581-50-step2-core-rule-854-776da7dd61")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_depth_roivectormarketdepth_rs_581_50_step2_core_rule_854_776da7dd61() {
    let mut __unsat_rerun_sym_000 = 4_198_000;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let roi_lb: i64 = i64::MIN + __unsat_rerun_sym_000;
    let roi_ub: i64 = i64::MAX;

    let depth: Vec<f64> = Vec::new();

    let start = roi_lb;
    let end = roi_lb;

    let _ = depth_below(&depth, start, end, roi_lb, roi_ub);
}

