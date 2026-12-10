//! Stellar network configuration and verification boundary. It never holds private keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Network {
    Testnet,
    Public,
}
#[derive(Debug, thiserror::Error)]
pub enum NetworkError {
    #[error("unsupported Stellar network")]
    Unsupported,
}
impl TryFrom<&str> for Network {
    type Error = NetworkError;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "testnet" => Ok(Self::Testnet),
            "public" => Ok(Self::Public),
            _ => Err(NetworkError::Unsupported),
        }
    }
}
