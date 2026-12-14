use actix_web::{HttpResponse, web};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Debug, Deserialize, Serialize)]
pub struct Subscription {
    pub name: String,
    pub email: String,
}

pub async fn subscribe(form: web::Json<Subscription>, database: web::Data<PgPool>) -> HttpResponse {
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
        Ok(_) => HttpResponse::Ok().finish(),
        Err(error) => {
            eprintln!("Failed to save subscription: {error}");
            HttpResponse::InternalServerError().finish()
        }
    }
}
