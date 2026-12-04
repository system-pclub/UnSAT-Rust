#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-tree-rs-65-13-step2-core-rule-854-1f1e408c94")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_tree_rs_65_13_step2_supplement_1_1f1e408c94() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let t: crate::tree::Tree<i32> = crate::tree::Tree::new(__unsat_rerun_sym_000, __unsat_rerun_sym_001);
    let _ = t.node(__unsat_rerun_sym_002);
}

