#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-utilities-rs-11-14-step2-supplement-21-97c00b0692")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_utilities_rs_11_14_step2_supplement_21_97c00b0692() {
    let mut __unsat_rerun_sym_000 = 0xAB;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let data: [u8; 1] = [__unsat_rerun_sym_000];
    let bytes = crate::utilities::typed_to_bytes(&data);
    let _ = bytes.as_ptr();
    let _ = bytes.len();
}

