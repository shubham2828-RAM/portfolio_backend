use serde::{Deserialize, Serialize};
use mongodb::bson::oid::ObjectId;

// For incoming requests (from frontend)
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ContactInput {
    pub name: String,
    pub email: String,
    pub message: String,
}

// For database storage
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Contact {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub name: String,
    pub email: String,
    pub message: String,
    pub created_at: String,
}