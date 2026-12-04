#[allow(missing_docs)]
#[cfg(feature = "unsat-poc-src-binary-de-rs-96-28-step2-core-rule-444-ff469cf648")]
#[no_mangle]
pub extern "C" fn __unsat_poc_src_binary_de_rs_96_28_step2_core_rule_444_ff469cf648() {
    let mut __unsat_rerun_sym_000 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_000, "__unsat_rerun_sym_000");
    let mut __unsat_rerun_sym_001 = true;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_001, "__unsat_rerun_sym_001");
    let mut __unsat_rerun_sym_002 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_002, "__unsat_rerun_sym_002");
    let mut __unsat_rerun_sym_003 = 0;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_003, "__unsat_rerun_sym_003");
    let mut __unsat_rerun_sym_004 = 1;
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_004, "__unsat_rerun_sym_004");
    let mut __unsat_rerun_sym_005 = 'a>(&self, data: &';
    klee_ext_bind::make_symbolic!(&mut __unsat_rerun_sym_005, "__unsat_rerun_sym_005");
    use core::cell::Cell;
    use serde::de::{DeserializeSeed, IgnoredAny, MapAccess, Visitor};

    struct OneTokenReader {
        done: Cell<bool>,
    }

    impl std::io::Read for OneTokenReader {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            if self.done.get() || out.is_empty() {
                return Ok(__unsat_rerun_sym_000);
            }
            self.done.set(__unsat_rerun_sym_001);
            out[__unsat_rerun_sym_002] = __unsat_rerun_sym_003;
            Ok(__unsat_rerun_sym_004)
        }
    }

    struct DummyResolver;

    impl crate::binary::TokenResolver for DummyResolver {
        fn resolve(&self, _token: u16) -> Option<&str> {
            None
        }
    }

    struct DummyFlavor;

    impl crate::Encoding for DummyFlavor {
        fn decode<__unsat_rerun_sym_005a [u8]) -> std::borrow::Cow<'a, str> {
            std::borrow::Cow::Borrowed(core::str::from_utf8(data).unwrap_or(""))
        }
    }

    impl crate::binary::BinaryFlavor for DummyFlavor {
        fn visit_f32(&self, data: [u8; 4]) -> f32 {
            f32::from_le_bytes(data)
        }

        fn visit_f64(&self, data: [u8; 8]) -> f64 {
            f64::from_le_bytes(data)
        }
    }

    struct AnySeed;

    impl<'de> DeserializeSeed<'de> for AnySeed {
        type Value = ();

        fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            let _ = IgnoredAny::deserialize(deserializer)?;
            Ok(())
        }
    }

    let reader = OneTokenReader { done: Cell::new(false) };
    let mut de = crate::binary::de::BinaryReaderDeserializer {
        reader: crate::binary::reader::TokenReader::new(reader),
        config: crate::binary::de::BinaryConfig {
            resolver: &DummyResolver,
            failed_resolve_strategy: crate::binary::resolver::FailedResolveStrategy::Ignore,
            flavor: DummyFlavor,
        },
    };

    let de_ptr: *const &mut crate::binary::de::BinaryReaderDeserializer<
        '_,
        DummyResolver,
        DummyFlavor,
        OneTokenReader,
    > = &mut &mut de;

    let mut map = crate::binary::de::BinaryReaderMap::new(de_ptr, true);
    let _ = MapAccess::next_key_seed(&mut map, AnySeed);
}

