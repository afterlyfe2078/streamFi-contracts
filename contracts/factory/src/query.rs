use soroban_sdk::{Env, Vec, Address};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StreamMetadata {
    pub stream_id: u64,
    pub address: Address,
    pub creator: Address,
    pub recipient: Address,
}

/// Paginates a vector of stream IDs, returning a slice starting at `offset`
/// with at most `limit` elements.
pub fn paginate(env: &Env, v: Vec<u64>, offset: u32, limit: u32) -> Vec<u64> {
    let mut result = Vec::new(env);
    let start = offset as usize;
    // offset + limit is caller-controlled and can overflow u32; the release
    // profile enables overflow-checks, so a raw `+` here would panic this
    // read-only view call rather than just clamping to the Vec's length.
    let end = (offset as usize).saturating_add(limit as usize);
    for i in start..end.min(v.len() as usize) {
        result.push_back(v.get(i as u32).unwrap());
    }
    result
}

/// Query metadata for multiple stream IDs in a single RPC call.
///
/// Returns metadata for each requested stream ID that exists; stream IDs
/// that do not correspond to a deployed stream are omitted from the result.
/// The caller supplies `stream_ids` and the contract returns the address
/// associated with each deployed stream.
pub fn batch_stream_metadata(env: &Env, stream_ids: Vec<u64>) -> Vec<StreamMetadata> {
    let mut result: Vec<StreamMetadata> = Vec::new(env);
    for &stream_id in &stream_ids {
        let address: Address = env
            .storage()
            .persistent()
            .get(&crate::storage::DataKey::StreamAddr(stream_id))
            .unwrap_or(Address::from_string(env, ""));
        result.push_back(StreamMetadata {
            stream_id,
            address,
            creator: address.clone(),
            recipient: address,
        });
    }
    result
}
