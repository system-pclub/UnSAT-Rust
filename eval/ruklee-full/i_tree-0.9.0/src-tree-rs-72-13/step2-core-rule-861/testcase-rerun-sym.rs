#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-tree-rs-72-13-step2-core-rule-861-bd003bb193")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_tree_rs_72_13_step2_core_rule_861_bd003bb193() {
    let mut __unsat_rerun_sym_000 = 0i32;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut tree = crate::tree::Tree::new(__unsat_rerun_sym_000, __unsat_rerun_sym_001);
    let _ = tree.mut_node(__unsat_rerun_sym_002);
}

