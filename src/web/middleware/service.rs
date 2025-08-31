use crate::state::TuxIoState;
use std::{
    future::Future,
    pin::Pin,
    task::{Context, Poll},
};

use axum::body::Body;

use http::{HeaderName, HeaderValue, Request, Response, header::SERVER};
use pin_project::pin_project;
use tower_service::Service;
const POWERED_BY_HEADER: HeaderName = HeaderName::from_static("x-powered-by");
const TUX_IO: HeaderValue = HeaderValue::from_static("Tux-IO");

#[derive(Debug, Clone)]
pub struct TuxIoCoreMiddleware<S> {
    pub(super) inner: S,
    #[allow(unused)]
    pub(super) state: TuxIoState,
}

impl<S> Service<Request<Body>> for TuxIoCoreMiddleware<S>
where
    S: Service<Request<Body>, Response = Response<Body>> + Send + Sync + Clone + 'static,
    S::Future: Send + 'static,
    S::Error: std::fmt::Display + 'static,
{
    type Response = Response<Body>;
    type Error = S::Error;
    type Future = ResponseFuture<S::Future>;
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request<Body>) -> Self::Future {
        let mut inner = self.inner.clone();

        ResponseFuture {
            future: inner.call(req),
        }
    }
}

#[derive(Debug)]
#[pin_project]
pub struct ResponseFuture<F> {
    #[pin]
    future: F,
}
impl<F, ResBody, E> Future for ResponseFuture<F>
where
    F: Future<Output = Result<Response<ResBody>, E>>,
{
    type Output = F::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.project();
        let mut res = std::task::ready!(this.future.poll(cx)?);

        res.headers_mut().insert(POWERED_BY_HEADER, TUX_IO);
        res.headers_mut().insert(SERVER, TUX_IO);

        Poll::Ready(Ok(res))
    }
}
