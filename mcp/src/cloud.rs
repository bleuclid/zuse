use super::server::{limit, route, Storage};
use futures_util::StreamExt;
use worker::*;
struct Bindings {
    env: Env,
    ip: String,
}
impl Storage for Bindings {
    async fn read(&self, key: &str, offset: u64, length: u64) -> std::result::Result<Vec<u8>, ()> {
        let blob = self
            .env
            .bucket("INDEX")
            .map_err(|_| ())?
            .get(key)
            .range(Range::OffsetWithLength { offset, length })
            .execute()
            .await
            .map_err(|_| ())?
            .ok_or(())?;
        blob.body().ok_or(())?.bytes().await.map_err(|_| ())
    }
    fn ready(&self) -> bool {
        self.env.bucket("FEEDBACK").is_ok() && self.env.rate_limiter("FEEDBACK_LIMIT").is_ok()
    }
    async fn allow(&self) -> std::result::Result<bool, ()> {
        self.env
            .rate_limiter("FEEDBACK_LIMIT")
            .map_err(|_| ())?
            .limit(self.ip.clone())
            .await
            .map(|out| out.success)
            .map_err(|_| ())
    }
    async fn save(&self, digest: &str, data: Vec<u8>) -> std::result::Result<(), ()> {
        self.env
            .bucket("FEEDBACK")
            .map_err(|_| ())?
            .put(format!("v1/{digest}.json"), data)
            .only_if(Conditional {
                etag_does_not_match: Some("*".into()),
                ..Default::default()
            })
            .http_metadata(HttpMetadata {
                content_type: Some("application/json".into()),
                ..Default::default()
            })
            .custom_metadata([("consent".into(), "reviewed-v1".into())])
            .execute()
            .await
            .map(|_| ())
            .map_err(|_| ())
    }
}
#[event(fetch)]
pub async fn main(mut req: Request, env: Env, _: Context) -> Result<Response> {
    let url = req.url()?;
    let mut body = Vec::new();
    if req.inner().body().is_some() {
        let mut stream = req.stream()?;
        while let Some(part) = stream.next().await {
            let part = part?;
            if part.len() > limit(url.path()) - body.len() {
                return Response::error("Request too large", 413);
            }
            body.extend_from_slice(&part);
        }
    }
    let header = |key: &str| req.headers().get(key).ok().flatten().unwrap_or_default();
    let mut ip = header("CF-Connecting-IP");
    if ip.is_empty() {
        ip = "unknown".into()
    }
    let (status, value) = route(
        &Bindings { env, ip },
        &url,
        &req.method().to_string(),
        header,
        &body,
    )
    .await;
    let mut res = if value.is_null() {
        Response::empty()?
    } else {
        Response::from_json(&value)?
    }
    .with_status(status);
    let headers = res.headers_mut();
    headers.set("Cache-Control", "no-store")?;
    headers.set("X-Content-Type-Options", "nosniff")?;
    if status == 405 {
        headers.set(
            "Allow",
            if url.path().starts_with("/api") && url.path() != "/api/feedback" {
                "GET"
            } else {
                "POST"
            },
        )?
    }
    Ok(res)
}
