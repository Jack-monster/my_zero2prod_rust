use actix_web::{HttpResponse, web};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Debug, Deserialize, Serialize)]
pub struct Subscription {
    pub name: String,
    pub email: String,
}

#[tracing::instrument(skip_all)]
pub async fn subscribe(form: web::Json<Subscription>, database: web::Data<PgPool>) -> HttpResponse {
    tracing::debug!("开始处理订阅请求");
    let result = sqlx::query!(
        "INSERT INTO subscription (id, email, name, subscribed_at)
         VALUES (gen_random_uuid(), $1, $2, now())
         ON CONFLICT (email) DO NOTHING",
        form.email,
        form.name,
    )
    .execute(database.get_ref())
    .await;

    match result {
        Ok(res) => {
            let inserted = res.rows_affected() == 1;
            tracing::info!(inserted, "订阅操作执行完成");
            HttpResponse::Ok().finish()
        }
        Err(error) => {
            tracing::error!(%error, "新增数据失败");
            HttpResponse::InternalServerError().finish()
        }
    }
}
