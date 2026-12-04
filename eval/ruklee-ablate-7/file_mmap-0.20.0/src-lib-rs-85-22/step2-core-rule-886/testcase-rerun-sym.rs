#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-lib-rs-85-22-step2-core-rule-886-b356b1f8c4")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_lib_rs_85_22_step2_core_rule_886_b356b1f8c4() {
    let mut __unsat_rerun_sym_000 = true;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = true;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = true;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = true;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    use std::fs::OpenOptions;
    use std::io::Write;
    use std::path::PathBuf;

    let path: PathBuf = std::env::temp_dir().join("unsat_poc_src_lib_rs_85_22");
    let file = OpenOptions::new()
        .read(__unsat_rerun_sym_000)
        .write(__unsat_rerun_sym_001)
        .create(__unsat_rerun_sym_002)
        .truncate(__unsat_rerun_sym_003)
        .open(&path)
        .unwrap();
    file.set_len(__unsat_rerun_sym_004).unwrap();

    let mut fm = FileMmap::new(&path).unwrap();
    fm.write(__unsat_rerun_sym_005, &[]).unwrap();

    let mut sink = Vec::new();
    sink.write_all(&[]).unwrap();
}

