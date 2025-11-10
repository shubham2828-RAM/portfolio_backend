use actix_web::{web, HttpResponse};
use mongodb::{Database, Collection};
use chrono::Utc;
use crate::contact_models::{Contact, ContactInput};
use crate::errors::AppError;

pub async fn submit_contact(
    db: web::Data<Database>,
    contact_input: web::Json<ContactInput>,
) -> Result<HttpResponse, AppError> {
    // Validate required fields
    if contact_input.name.trim().is_empty() {
        return Err(AppError {
            message: "Name is required".to_string(),
            error_type: crate::errors::ErrorType::Validation,
        });
    }

    if contact_input.email.trim().is_empty() {
        return Err(AppError {
            message: "Email is required".to_string(),
            error_type: crate::errors::ErrorType::Validation,
        });
    }

    if contact_input.message.trim().is_empty() {
        return Err(AppError {
            message: "Message is required".to_string(),
            error_type: crate::errors::ErrorType::Validation,
        });
    }

    let collection: Collection<Contact> = db.collection("contacts");

    // Convert ContactInput to Contact (add created_at)
    let contact = Contact {
        id: None,
        name: contact_input.name.clone(),
        email: contact_input.email.clone(),
        message: contact_input.message.clone(),
        created_at: Utc::now().to_string(), // need to change
    };

    let result = collection.insert_one(contact, None).await?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "message": "Contact submitted successfully",
        "id": result.inserted_id.to_string()
    })))
}

pub async fn get_contacts(db: web::Data<Database>) -> Result<HttpResponse, AppError> {
    let collection: Collection<Contact> = db.collection("contacts");
    let mut contacts = collection.find(None, None).await?;

    let mut result = Vec::new();
    while contacts.advance().await? {
        result.push(contacts.deserialize_current()?);
    }

    Ok(HttpResponse::Ok().json(result))
}