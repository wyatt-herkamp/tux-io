use std::marker::PhantomData;

use crate::web::authorization::permissions::PermissionCheck;

#[derive(Clone, Debug, PartialEq)]
pub enum S3Authentication<PC: PermissionCheck = ()> {
    /// Session Value from Cookie
    Hidden(PhantomData<PC>),
}
