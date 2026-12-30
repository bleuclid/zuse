// Forward the original URL, body and Origin through the private service binding.
use worker::*;
#[event(fetch)]
pub async fn main(req: Request, env: Env, _: Context) -> Result<Response> {
    env.service("ENGINE")?.fetch_request(req).await
}
