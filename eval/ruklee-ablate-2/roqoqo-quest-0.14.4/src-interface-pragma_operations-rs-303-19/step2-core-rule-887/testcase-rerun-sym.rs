#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-interface-pragma-operations-rs-303-19-step2-core-rule-887-36a9f97fc9")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_interface_pragma_operations_rs_303_19_step2_core_rule_887_36a9f97fc9() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 3;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    let mut __unsat_rerun_sym_006 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_006, "__unsat_rerun_sym_006");
    let mut __unsat_rerun_sym_007 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_007, "__unsat_rerun_sym_007");
    let mut __unsat_rerun_sym_008 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_008, "__unsat_rerun_sym_008");
    let mut __unsat_rerun_sym_009 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_009, "__unsat_rerun_sym_009");
    let mut __unsat_rerun_sym_010 = false;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_010, "__unsat_rerun_sym_010");
    let mut __unsat_rerun_sym_011 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_011, "__unsat_rerun_sym_011");
    let mut __unsat_rerun_sym_012 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_012, "__unsat_rerun_sym_012");
    let mut __unsat_rerun_sym_013 = 0.0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_013, "__unsat_rerun_sym_013");
    use num_complex::Complex64;
    use roqoqo::operations::PragmaRandomNoise;

    let seeds_box = Box::new([11_u64, 22_u64]);
    let seeds_ptr = Box::into_raw(seeds_box) as *mut std::os::raw::c_ulong;

    let qureg = Qureg {
        quest_env: quest_sys::QuESTEnv {
            rank: __unsat_rerun_sym_000,
            numRanks: __unsat_rerun_sym_001,
            seeds: seeds_ptr,
            numSeeds: __unsat_rerun_sym_002,
            cuConfig: std::ptr::null_mut(),
        },
        quest_qureg: quest_sys::Qureg {
            isDensityMatrix: __unsat_rerun_sym_003,
            numQubitsRepresented: __unsat_rerun_sym_004,
            numQubitsInStateVec: __unsat_rerun_sym_005,
            numAmpsPerChunk: __unsat_rerun_sym_006,
            numAmpsTotal: __unsat_rerun_sym_007,
            chunkId: __unsat_rerun_sym_008,
            numChunks: __unsat_rerun_sym_009,
            stateVec: quest_sys::ComplexArray {
                real: std::ptr::null_mut(),
                imag: std::ptr::null_mut(),
            },
            pairStateVec: quest_sys::ComplexArray {
                real: std::ptr::null_mut(),
                imag: std::ptr::null_mut(),
            },
            deviceStateVec: quest_sys::ComplexArray {
                real: std::ptr::null_mut(),
                imag: std::ptr::null_mut(),
            },
            firstLevelReduction: std::ptr::null_mut(),
            secondLevelReduction: std::ptr::null_mut(),
            cuStateVec: std::ptr::null_mut(),
            deviceCuStateVec: std::ptr::null_mut(),
            cuConfig: std::ptr::null_mut(),
            qasmLog: std::ptr::null_mut(),
        },
        is_density_matrix: __unsat_rerun_sym_010,
    };

    let op = PragmaRandomNoise::new(
        __unsat_rerun_sym_011,
        0.0.into(),
        0.0.into(),
        0.0.into(),
    );

    let mut qureg = qureg;
    let _ = crate::interface::pragma_operations::execute_pragma_random_noise(&op, &mut qureg);

    let _ = Complex64::new(__unsat_rerun_sym_012, __unsat_rerun_sym_013);
}

