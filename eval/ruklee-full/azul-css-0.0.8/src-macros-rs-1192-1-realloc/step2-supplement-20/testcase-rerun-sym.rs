#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-1192-1-realloc-step2-supplement-20-de2f07a3a9")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_1192_1_realloc_step2_supplement_20_de2f07a3a9() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 4;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 4;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    use crate::corety::AzString;
    use crate::props::layout::grid::{GridAreaDefinition, GridAreaDefinitionVec};

    let area = GridAreaDefinition {
        name: AzString::from_const_str("a"),
        row_start: __unsat_rerun_sym_000,
        row_end: __unsat_rerun_sym_001,
        column_start: __unsat_rerun_sym_002,
        column_end: __unsat_rerun_sym_003,
    };

    let mut v = GridAreaDefinitionVec::from_vec(vec![area]);
    let _ = GridAreaDefinitionVec::with_capacity(__unsat_rerun_sym_004);
    v.push(GridAreaDefinition {
        name: AzString::from_const_str("b"),
        row_start: __unsat_rerun_sym_005,
        row_end: __unsat_rerun_sym_006,
        column_start: __unsat_rerun_sym_007,
        column_end: __unsat_rerun_sym_008,
    });
}

