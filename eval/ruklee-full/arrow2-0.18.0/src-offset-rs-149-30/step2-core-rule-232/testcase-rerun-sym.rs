#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-offset-rs-149-30-step2-core-rule-232-2a2b137053")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_offset_rs_149_30_step2_supplement_16_2a2b137053() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let receiver = crate::offset::Offsets::<i32>::new_zeroed(__unsat_rerun_sym_000);
    let _ = receiver.last();
}

