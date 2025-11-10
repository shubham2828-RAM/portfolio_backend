use actix_web::{HttpResponse, ResponseError};
use std::fmt;

#[derive(Debug)]
pub struct AppError {
    pub message: String,
    pub error_type: ErrorType,
}

#[derive(Debug)]
pub enum ErrorType {
    Database,
    Validation,
    NotFound,
    Internal,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        match self.error_type {
            ErrorType::Database => HttpResponse::InternalServerError().json(
                serde_json::json!({"error": "Database error", "message": self.message})
            ),
            ErrorType::Validation => HttpResponse::BadRequest().json(
                serde_json::json!({"error": "Validation error", "message": self.message})
            ),
            ErrorType::NotFound => HttpResponse::NotFound().json(
                serde_json::json!({"error": "Not found", "message": self.message})
            ),
            ErrorType::Internal => HttpResponse::InternalServerError().json(
                serde_json::json!({"error": "Internal server error", "message": self.message})
            ),
        }
    }
}

impl From<mongodb::error::Error> for AppError {
    fn from(error: mongodb::error::Error) -> Self {
        AppError {
            message: error.to_string(),
            error_type: ErrorType::Database,
        }
    }
}