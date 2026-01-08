use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use chrono::{NaiveDate, Utc, Datelike};
use serde::{Deserialize, Serialize};
use std::fmt;

// Request structure for incoming JSON
#[derive(Deserialize)]
struct AgeRequest {
    date_of_birth: String,  // Format: "YYYY-MM-DD"
}

// Response structure for outgoing JSON
#[derive(Serialize)]
struct AgeResponse {
    age: u32,
    message: String,
    date_of_birth: String,
    calculated_on: String,
}

// Custom error type
#[derive(Debug)]
enum AgeError {
    InvalidDateFormat,
    FutureDate,
    CalculationError,
}

impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgeError::InvalidDateFormat => write!(f, "Invalid date format. Use YYYY-MM-DD"),
            AgeError::FutureDate => write!(f, "Date of birth cannot be in the future"),
            AgeError::CalculationError => write!(f, "Error calculating age"),
        }
    }
}

// Calculate age from date string
fn calculate_age(date_str: &str) -> Result<u32, AgeError> {
    // Parse the date string
    let birth_date = NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
        .map_err(|_| AgeError::InvalidDateFormat)?;
    
    // Get current date
    let current_date = Utc::now().naive_utc().date();
    
    // Check if birth date is in the future
    if birth_date > current_date {
        return Err(AgeError::FutureDate);
    }
    
    // Calculate age
    let age = current_date.year() - birth_date.year();
    
    // Adjust if birthday hasn't occurred yet this year
    let has_birthday_occurred = (current_date.month(), current_date.day()) 
        >= (birth_date.month(), birth_date.day());
    
    let final_age = if has_birthday_occurred {
        age as u32
    } else {
        (age - 1) as u32
    };
    
    Ok(final_age)
}

// Health check endpoint
async fn health_check() -> impl Responder {
    HttpResponse::Ok().body("Age Calculator API is running!")
}

// Age calculator endpoint
async fn calculate_age_endpoint(data: web::Json<AgeRequest>) -> impl Responder {
    match calculate_age(&data.date_of_birth) {
        Ok(age) => {
            let response = AgeResponse {
                age,
                message: format!("You are {} years old", age),
                date_of_birth: data.date_of_birth.clone(),
                calculated_on: Utc::now().format("%Y-%m-%d").to_string(),
            };
            HttpResponse::Ok().json(response)
        }
        Err(err) => {
            let error_response = serde_json::json!({
                "error": err.to_string(),
                "date_provided": data.date_of_birth,
                "expected_format": "YYYY-MM-DD"
            });
            HttpResponse::BadRequest().json(error_response)
        }
    }
}

// Another endpoint using query parameters
async fn calculate_age_query(params: web::Query<AgeRequest>) -> impl Responder {
    match calculate_age(&params.date_of_birth) {
        Ok(age) => {
            let response = AgeResponse {
                age,
                message: format!("You are {} years old", age),
                date_of_birth: params.date_of_birth.clone(),
                calculated_on: Utc::now().format("%Y-%m-%d").to_string(),
            };
            HttpResponse::Ok().json(response)
        }
        Err(err) => {
            let error_response = serde_json::json!({
                "error": err.to_string(),
                "date_provided": params.date_of_birth,
                "expected_format": "YYYY-MM-DD"
            });
            HttpResponse::BadRequest().json(error_response)
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logger
    env_logger::init();
    
    println!("Starting Age Calculator API on http://127.0.0.1:8080");
    println!("Endpoints available:");
    println!("  GET  /health");
    println!("  POST /calculate-age (with JSON body)");
    println!("  GET  /calculate-age?date_of_birth=YYYY-MM-DD");
    
    HttpServer::new(|| {
        App::new()
            // Health check endpoint
            .route("/health", web::get().to(health_check))
            // JSON endpoint (POST request with JSON body)
            .route("/calculate-age", web::post().to(calculate_age_endpoint))
            // Query parameter endpoint (GET request)
            .route("/calculate-age", web::get().to(calculate_age_query))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}