use actix_web::{App, HttpServer, middleware::Logger, rt::{spawn, signal}};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let host = ("127.0.0.1", 8080);
    println!("Starting server at http://{}:{}", host.0, host.1);

    let server = HttpServer::new(|| App::new().wrap(Logger::default()).configure(rust_app::configure))
        .bind(host)?
        .run();

    // Graceful shutdown on CTRL+C using actix runtime signal helper
    let handle = server.handle();
    spawn(async move {
        if let Err(e) = signal::ctrl_c().await {
            log::error!("Failed to listen for ctrl_c: {}", e);
            return;
        }
        log::info!("Shutdown signal received, stopping server...");
        handle.stop(true).await;
    });

    // Wait for server to complete
    server.await
}
