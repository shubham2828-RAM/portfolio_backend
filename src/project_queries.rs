use actix_web::{web, HttpResponse};
use mongodb::{Database, Collection};
use crate::project_models::Project;
use crate::errors::AppError;

pub async fn get_projects(db: web::Data<Database>) -> Result<HttpResponse, AppError> {
    let collection: Collection<Project> = db.collection("projects");
    let mut projects = collection.find(None, None).await?;

    let mut result = Vec::new();
    while projects.advance().await? {
        result.push(projects.deserialize_current()?);
    }

    if result.is_empty() {
        let sample_projects = vec![
            Project {
                id: None,
                title: "Buyer Communication Platform".to_string(),
                description: "Scalable communication system at RapidShyp featuring seller-branded chat, manual call functionality, and automated WhatsApp/SMS/Email notifications for order events.".to_string(),
                features: vec![
                    "Real-time chat system".to_string(),
                    "Automated message triggers".to_string(),
                    "Webhook integration".to_string(),
                    "Multi-channel notifications".to_string(),
                ],
                tech: vec!["Rust".to_string(), "Actix-Web".to_string(), "MongoDB".to_string(), "Redis".to_string(), "Docker".to_string()],
                highlight: true,
            },
            Project {
                id: None,
                title: "Institute Management System".to_string(),
                description: "Desktop-based management system for Bright Career Institute to handle student records, fee tracking, and staff details with modular design.".to_string(),
                features: vec![
                    "Student record management".to_string(),
                    "Fee tracking system".to_string(),
                    "Staff management".to_string(),
                    "Modular architecture".to_string(),
                ],
                tech: vec!["Java".to_string(), "AWT".to_string(), "SQL".to_string()],
                highlight: false,
            },
        ];
        return Ok(HttpResponse::Ok().json(sample_projects));
    }

    Ok(HttpResponse::Ok().json(result))
}

pub async fn get_project(
    db: web::Data<Database>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let collection: Collection<Project> = db.collection("projects");
    let project_id = path.into_inner();

    if let Some(project) = collection.find_one(None, None).await? {
        Ok(HttpResponse::Ok().json(project))
    } else {
        Err(AppError {
            message: "Project not found".to_string(),
            error_type: crate::errors::ErrorType::NotFound,
        })
    }
}