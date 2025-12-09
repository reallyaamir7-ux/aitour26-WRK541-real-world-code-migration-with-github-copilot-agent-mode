use actix_web::{test, App};

#[actix_rt::test]
async fn test_health() {
    // Use the library's configure function to register routes for testing
    let app = test::init_service(App::new().configure(rust_app::configure)).await;
    let req = test::TestRequest::get().uri("/health").to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
}


#[actix_rt::test]
async fn test_countries_and_monthly() {
    let app = test::init_service(App::new().configure(rust_app::configure)).await;

    // countries
    let req = test::TestRequest::get().uri("/countries").to_request();
    let resp = test::call_and_read_body(&app, req).await;
    let txt = String::from_utf8(resp.to_vec()).unwrap();
    assert!(txt.contains("England"));

    // monthly average for England/London/January
    let req = test::TestRequest::get()
        .uri("/countries/England/London/January")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
}
