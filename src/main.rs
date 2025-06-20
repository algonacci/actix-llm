use actix_web::{App, HttpServer, web};
use dotenv::dotenv;

mod index;
mod logging;
mod query;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    logging::init_logger();
    log::info!("Starting server at http://127.0.0.1:8080");
    HttpServer::new(|| {
        App::new()
            .wrap(logging::get_logger())
            .route("/", web::get().to(index::index))
            .route("/", web::post().to(query::query_openai))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
