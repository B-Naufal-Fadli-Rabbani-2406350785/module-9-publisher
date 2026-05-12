use borsh::{BorshDeserialize, BorshSerialize};
use crosstown_bus::{CrosstownBus, MessageHandler, HandleError};

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct UserCreatedEventMessage {
    pub user_id: String,
    pub user_name: String
}

pub struct UserCreatedHandler;

impl MessageHandler<UserCreatedEventMessage> for UserCreatedHandler {
    fn handle(&self, message: Box<UserCreatedEventMessage>) -> Result<(), HandleError> {
        println!("Handling user created event: {:?}", message);
        Ok(())
    }

    fn get_handler_action(&self) -> String {
        "user_created".to_string()
    }
}

fn main() {
    let mut p =
CrosstownBus::new_queue_publisher("amqp://guest:guest@host.docker.internal:5672".to_owned(
)).unwrap();
    _ = p.publish_event("user_created".to_owned(), UserCreatedEventMessage {
user_id: "1".to_owned(), user_name: "2406350785-Amir".to_owned() });
    _ = p.publish_event("user_created".to_owned(), UserCreatedEventMessage {
user_id: "2".to_owned(), user_name: "2406350785-Budi".to_owned() });
    _ = p.publish_event("user_created".to_owned(), UserCreatedEventMessage {
user_id: "3".to_owned(), user_name: "2406350785-Cica".to_owned() });
    _ = p.publish_event("user_created".to_owned(), UserCreatedEventMessage {
user_id: "4".to_owned(), user_name: "2406350785-Dira".to_owned() });
    _ = p.publish_event("user_created".to_owned(), UserCreatedEventMessage {
user_id: "5".to_owned(), user_name: "2406350785-Emir".to_owned() });
}