use axum::extract::{FromRef, FromRequestParts};
use http::request::Parts;

use crate::state::TuxIoState;

#[derive(Debug, Clone)]
pub struct BucketState {
    pub name: String,
}
/// Extracted either by the host or the request path
impl<S> FromRequestParts<S> for BucketState
where
    TuxIoState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ();

    #[doc = " Perform the extraction."]
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let state = TuxIoState::from_ref(state);
        state.bucket_from_url(&parts.uri).ok_or(())
    }
}
