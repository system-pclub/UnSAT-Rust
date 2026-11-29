#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-macros-rs-1180-1-step2-core-rule-864-c1c1cc89f8")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_macros_rs_1180_1_step2_core_rule_864_c1c1cc89f8() {
    let mut __unsat_rerun_sym_000 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 4;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 4;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    use crate::props::layout::grid::{GridAreaDefinition, GridAreaDefinitionVecSlice};

    let backing = vec![
        GridAreaDefinition {
            name: crate::corety::AzString::from_const_str("a"),
            row_start: __unsat_rerun_sym_000,
            row_end: __unsat_rerun_sym_001,
            column_start: __unsat_rerun_sym_002,
            column_end: __unsat_rerun_sym_003,
        },
        GridAreaDefinition {
            name: crate::corety::AzString::from_const_str("b"),
            row_start: __unsat_rerun_sym_004,
            row_end: __unsat_rerun_sym_005,
            column_start: __unsat_rerun_sym_006,
            column_end: __unsat_rerun_sym_007,
        },
    ];

    let receiver = GridAreaDefinitionVecSlice {
        ptr: backing.as_ptr(),
        len: 1,
    };

    let _ = receiver.as_slice();
}

