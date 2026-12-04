#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-qvector-rs-qvector-rs-350-16-step2-core-rule-854-abd19bd5f5")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_qvector_rs_qvector_rs_350_16_step2_core_rule_854_abd19bd5f5() {
    let mut __unsat_rerun_sym_000 = 2;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    use crate::qvector::rs_qvector::{RSQVector, RSQVector256};

    let qv: crate::QVector = Vec::<u8>::new().into_iter().collect();
    let rs: RSQVector256 = RSQVector::from(qv);

    let _ = <RSQVector256 as crate::SelectQuad>::select(&rs, __unsat_rerun_sym_000, __unsat_rerun_sym_001);
}

