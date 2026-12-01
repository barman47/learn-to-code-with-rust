#[derive(Debug)]
enum DigitalContent {
    AudioFile,
    VideoFile,
}

#[derive(Debug)]
struct ChatMessage<T> {
    content: T,
    time: String,
}

impl ChatMessage<DigitalContent> {
    fn consume_entertainment(&self) {
        println!("{:?}", self.content);
    }
}

impl<T> ChatMessage<T> {
    fn retrieve_time(&self) -> String {
        self.time.clone()
    }
}
fn main() {
    let string_slice_message = ChatMessage {
        content: "Hello Mike",
        time: String::from("10:00am"),
    };
    println!("{:?}", string_slice_message.retrieve_time());

    let string_message = ChatMessage {
        content: String::from("Hello Mike"),
        time: String::from("11:00am"),
    };
    println!("{:?}", string_message.retrieve_time());

    let digital_message = ChatMessage {
        content: DigitalContent::VideoFile,
        time: String::from("12:00am"),
    };
    println!("{:?}", digital_message.retrieve_time());
    digital_message.consume_entertainment();
}
