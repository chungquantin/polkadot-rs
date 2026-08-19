pub static HTTP_URL: &str = "http://127.0.0.1:9944";
pub static WS_URL: &str = "ws://127.0.0.1:9944";

/// A list of well-known WebSocket endpoints for public chains in the
/// Polkadot ecosystem.
///
/// Ported from:
/// https://github.com/openguild-labs/asset-transfer-ui/blob/master/src/App.tsx
pub static WS_ENDPOINTS: [&str; 8] = [
	"wss://rpc.polkadot.io",
	"wss://polkadot.api.onfinality.io/public?ws",
	"wss://polkadot-rpc.dwellir.com",
	"wss://polkadot.public-rpc.com",
	"wss://polkadot-rpc.polkadot.network",
	"wss://polkadot.dotters.network",
	"wss://polkadot-rpc.pardus.network",
	"wss://polkadot.public.blastapi.io",
];
