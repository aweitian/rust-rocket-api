use rocket::fairing::AdHoc;
use rocket::http::{Header, Method, Status};
use rocket::request::Request;
use rocket::response::Response;

use crate::auth::{ANONYMOUS_PATHS, jwt};
use crate::auth::guards::{RequestAuth, RequestAuthState};

pub fn auth_fairing() -> AdHoc {
    AdHoc::on_response("JWT Auth", |req, res| {
        Box::pin(async move {
            if req.method() == Method::Options {
                return;
            }
            let path = route_path(req);
            if is_anonymous(&path) {
                req.local_cache(|| RequestAuthState(RequestAuth::None));
                return;
            }

            let auth = match req.headers().get_one("Authorization") {
                Some(a) => a,
                None => {
                    mark_unauthorized(req, res, None);
                    return;
                }
            };

            let token = match jwt::extract_bearer(auth) {
                Some(t) => t,
                None => {
                    mark_unauthorized(req, res, None);
                    return;
                }
            };

            match jwt::decode_token(token) {
                Ok(claims) => {
                    req.local_cache(|| RequestAuthState(RequestAuth::Authed(claims)));
                }
                Err(jwt::JwtError::Expired) => {
                    mark_unauthorized(req, res, Some("expired"));
                }
                Err(_) => {
                    mark_unauthorized(req, res, None);
                }
            }
        })
    })
}

fn route_path(req: &Request<'_>) -> String {
    if let Some(r) = req.route() {
        r.uri.path().to_string()
    } else {
        String::new()
    }
}

fn mark_unauthorized(req: &Request<'_>, res: &mut Response<'_>, header: Option<&'static str>) {
    let _ = req;
    res.set_status(Status::Unauthorized);
    if let Some(v) = header {
        res.set_header(Header::new("X-JWT-Error", v));
    }
}

pub fn is_anonymous(route_path: &str) -> bool {
    ANONYMOUS_PATHS.iter().any(|p| *p == route_path)
}
