use rocket::request::{FromRequest, Request};
use rocket::http::Status;
use rocket::request::Outcome;

use crate::auth::jwt::Claims;

#[derive(Clone)]
pub enum RequestAuth {
    Authed(Claims),
    None,
}

#[derive(Clone)]
pub struct RequestAuthState(pub RequestAuth);

#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub user_id: i64,
    pub username: String,
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for CurrentUser {
    type Error = ();

    async fn from_request(req: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        let state = req.local_cache(|| RequestAuthState(RequestAuth::None));
        match &state.0 {
            RequestAuth::Authed(claims) => Outcome::Success(CurrentUser {
                user_id: claims.sub,
                username: claims.username.clone(),
            }),
            RequestAuth::None => Outcome::Error((Status::Unauthorized, ())),
        }
    }
}
