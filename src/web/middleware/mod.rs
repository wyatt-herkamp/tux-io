use derive_more::From;
use tower::Layer;
mod service;
pub use service::*;

use crate::state::TuxIoState;

#[derive(Debug, Clone, From)]
pub struct TuxIOStandardMiddleware(pub TuxIoState);

impl<S> Layer<S> for TuxIOStandardMiddleware {
    type Service = TuxIoCoreMiddleware<S>;

    fn layer(&self, inner: S) -> Self::Service {
        TuxIoCoreMiddleware {
            inner,
            state: self.0.clone(),
        }
    }
}
