use share_models::User;

pub fn send_welcome_email(user: &User) {
    println!("Sending welcome email to: {} <{}>", user.name, user.email);
}

pub fn send_password_reset_email(user: &User) {
    println!("Sending password reset email to: {} <{}>", user.name, user.email);
}

pub fn send_notification_email(user: &User, message: &str) {
    println!("Sending notification to {}: {}", user.email, message);
}

// Configurable email service
pub struct EmailService;

impl EmailService {
    pub fn new() -> Self {
        Self
    }
    
    pub fn send_welcome(&self, user: &User) {
        println!("[EmailService] Welcome email to: {} <{}>", user.name, user.email);
    }
    
    pub fn send_custom(&self, user: &User, subject: &str, body: &str) {
        println!("[EmailService] To: {} <{}>", user.name, user.email);
        println!("Subject: {}", subject);
        println!("Body: {}", body);
    }
}