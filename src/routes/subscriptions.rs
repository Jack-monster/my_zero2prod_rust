use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Subscription {
    pub name: String,
    pub email: String,
}


/// 解析 JSON body，只做反序列化；字段校验留给后续章节。
pub async fn subscribe(form: web::Json<Subscription>) -> HttpResponse {
    println!(
        "New subscription. name: {}, email: {}",
        form.name, form.email
    );
    HttpResponse::Ok().finish()
}
