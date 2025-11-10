use actix_web::{web, HttpResponse};
use mongodb::Database;
use crate::portfolio_models::{Portfolio, Skill, Experience};
use crate::errors::AppError;

pub async fn get_portfolio(db: web::Data<Database>) -> Result<HttpResponse, AppError> {
    let portfolio_data = Portfolio {
        id: None,
        name: "Shubham Sharma".to_string(),
        title: "Backend Developer".to_string(),
        email: "shubhamj4646@gmail.com".to_string(),
        phone: "+91-7302720038".to_string(),
        linkedin: "https://linkedin.com/in/shubham-sharma".to_string(),
        summary: "Results-driven Backend Developer with hands-on experience in designing and developing scalable backend systems using Rust (Actix-Web, Tokio) and MongoDB within the logistics and buyer communication domains.".to_string(),
        achievements: vec![
            "Built end-to-end buyer communication features processing 10,000+ daily requests".to_string(),
            "Achieved 40% performance improvement through MongoDB query optimization".to_string(),
            "Revamped webhook systems for better async handling and reduced latency".to_string(),
        ],
    };

    Ok(HttpResponse::Ok().json(portfolio_data))
}

pub async fn get_skills(db: web::Data<Database>) -> Result<HttpResponse, AppError> {
    let skills = vec![
        Skill {
            id: None,
            category: "Languages".to_string(),
            skills: vec!["Java".to_string(), "Rust".to_string()],
        },
        Skill {
            id: None,
            category: "APIs & Messaging".to_string(),
            skills: vec!["REST".to_string(), "Kafka".to_string(), "Webhook Systems".to_string()],
        },
        Skill {
            id: None,
            category: "Databases".to_string(),
            skills: vec!["MongoDB".to_string(), "Redis".to_string(), "SQL".to_string()],
        },
        Skill {
            id: None,
            category: "Infrastructure".to_string(),
            skills: vec!["Docker".to_string(), "GitLab CI/CD".to_string(), "Microservices".to_string()],
        },
    ];

    Ok(HttpResponse::Ok().json(skills))
}

pub async fn get_experience(db: web::Data<Database>) -> Result<HttpResponse, AppError> {
    let experiences = vec![
        Experience {
            id: None,
            title: "Associate Software Engineer".to_string(),
            company: "RapidShyp · Gurugram".to_string(),
            period: "Apr 2025 – Present".to_string(),
            achievements: vec![
                "Designed and developed scalable backend microservices using Rust and Actix-Web".to_string(),
                "Built end-to-end buyer communication features including seller-branded chat and manual call functionality".to_string(),
                "Re-engineered B2C Shipment Tracking Webhook, processing 10,000+ daily requests with reduced latency".to_string(),
                "Optimized MongoDB queries achieving 40% performance improvement in report generation".to_string(),
            ],
            tech: vec!["Rust".to_string(), "Actix-Web".to_string(), "MongoDB".to_string(), "Docker".to_string()],
        },
    ];

    Ok(HttpResponse::Ok().json(experiences))
}