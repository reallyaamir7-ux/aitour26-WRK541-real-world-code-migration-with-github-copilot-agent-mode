use actix_web::web;

pub mod handlers;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(handlers::health)
        .service(handlers::hello)
        .route("/weather", web::get().to(handlers::weather))
        .route("/countries", web::get().to(handlers::countries))
        .route(
            "/countries/{country}/{city}/{month}",
            web::get().to(handlers::monthly_average),
        );
}
