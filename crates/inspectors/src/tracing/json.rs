//! JSON handling for trace configuration and results.

use alloy_rpc_types_trace::geth::GethDebugTracerConfig;
use serde::de::DeserializeOwned;

#[cfg(not(feature = "sonic-rs"))]
pub use serde_json::Error as TracerConfigError;
#[cfg(feature = "sonic-rs")]
pub use sonic_rs::Error as TracerConfigError;

#[cfg(all(feature = "js-tracer", not(feature = "sonic-rs")))]
pub(crate) use serde_json::from_str;
#[cfg(all(feature = "js-tracer", feature = "sonic-rs"))]
pub(crate) use sonic_rs::from_str;

#[cfg(not(feature = "sonic-rs"))]
pub(crate) use serde_json::to_string;
#[cfg(feature = "sonic-rs")]
pub(crate) use sonic_rs::to_string;

/// Decodes a Geth tracer config with the selected JSON codec. A null config uses the default.
pub fn decode_tracer_config<T: DeserializeOwned + Default>(
    config: &GethDebugTracerConfig,
) -> Result<T, TracerConfigError> {
    if config.is_null() {
        return Ok(T::default());
    }

    #[cfg(feature = "sonic-rs")]
    return sonic_rs::from_value(&sonic_rs::to_value(&config.0)?);

    #[cfg(not(feature = "sonic-rs"))]
    T::deserialize(&config.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy_rpc_types_trace::geth::{CallConfig, mux::MuxConfig};

    #[test]
    fn handles_default_explicit_and_invalid_configs() {
        let default =
            decode_tracer_config::<CallConfig>(&GethDebugTracerConfig::default()).unwrap();
        assert_eq!(default, CallConfig::default());

        let config = GethDebugTracerConfig(serde_json::json!({
            "callTracer": {"onlyTopCall": true, "withLog": true}
        }));
        let mux = decode_tracer_config::<MuxConfig>(&config).unwrap();
        let call = mux.0.values().next().unwrap().as_ref().unwrap();
        let call = decode_tracer_config::<CallConfig>(call).unwrap();
        assert_eq!(call.only_top_call, Some(true));
        assert_eq!(call.with_log, Some(true));

        let malformed = GethDebugTracerConfig(serde_json::json!({"onlyTopCall": "yes"}));
        assert!(decode_tracer_config::<CallConfig>(&malformed).is_err());
    }
}
