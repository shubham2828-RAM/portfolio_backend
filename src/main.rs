// Import all modules directly
pub mod application;
pub mod config;
pub mod mongodb;
pub mod portfolio_models;
pub mod portfolio_queries;
pub mod contact_models;
pub mod contact_queries;
pub mod project_models;
pub mod project_queries;
pub mod errors;
pub mod constants;

use actix_web::{web, App, HttpServer};
use actix_cors::Cors;
use mongodb::{connect_db, init_collections};
use config::Config;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let config = Config::new();
    let database = connect_db(&config).await.expect("Failed to connect to database");

    init_collections(&database).await.expect("Failed to initialize collections");

    println!("🚀 Server running on {}:{}", config.host, config.port);

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .wrap(cors)
            .app_data(web::Data::new(database.clone()))
            // Portfolio routes
            .route("/api/portfolio", web::get().to(portfolio_queries::get_portfolio))
            .route("/api/skills", web::get().to(portfolio_queries::get_skills))
            .route("/api/experience", web::get().to(portfolio_queries::get_experience))
            // Contact routes
            .route("/api/contact", web::post().to(contact_queries::submit_contact))
            .route("/api/contacts", web::get().to(contact_queries::get_contacts))
            // Project routes
            .route("/api/projects", web::get().to(project_queries::get_projects))
            .route("/api/projects/{id}", web::get().to(project_queries::get_project))
    })
        .bind((config.host.as_str(), config.port))?
        .run()
        .await
}