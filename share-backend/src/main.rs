use share_models::User;
use email_service::{send_welcome_email, EmailService};
use serde_json;

fn main() {
    // Create a user
    let user = User::new(1, "seam", "seamkabir06@gmail.com");
    
    // Example 1: Simple function usage
    println!("=== Simple Function ===");
    send_welcome_email(&user);
    
    // Example 2: Struct-based usage
    println!("\n=== Email Service Struct ===");
    let email_service = EmailService::new();
    email_service.send_welcome(&user);
    email_service.send_custom(
        &user, 
        "Your Order Confirmation", 
        "Thank you for your order!"
    );
    
    // Example 3: JSON serialization (if needed)
    println!("\n=== JSON Serialization ===");
    let json = serde_json::to_string(&user).unwrap();
    println!("User as JSON: {}", json);
    
    // Example 4: Multiple email types
    println!("\n=== Multiple Email Types ===");
    send_welcome_email(&user);
    email_service::send_password_reset_email(&user);
    email_service::send_notification_email(&user, "Your account was updated successfully!");
}