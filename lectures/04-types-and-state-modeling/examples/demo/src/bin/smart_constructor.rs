//! 第6節：中身を非公開にして、検査を通った値だけを作らせる。
mod log {
    /// 空でないメッセージ。フィールドが非公開なので、外からは new を通してしか作れない。
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Message(String);

    impl Message {
        /// 前後の空白を取り、空なら None。検査はここ一か所だけにある。
        pub fn new(text: &str) -> Option<Message> {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(Message(trimmed.to_string()))
            }
        }

        /// 中身は読めるが、書き換える手段は公開しない。
        pub fn as_str(&self) -> &str {
            &self.0
        }
    }
}

use log::Message;

// Message を受け取る関数は、空でないことをもう検査しなくてよい。
fn shout(message: &Message) -> String {
    format!("{}!", message.as_str())
}

fn main() {
    for input in ["  起動  ", "   ", "停止"] {
        match Message::new(input) {
            Some(m) => println!("{input:?} -> {}", shout(&m)),
            None => println!("{input:?} -> 空のメッセージ"),
        }
    }
    // log::Message("".into()) とは書けない（E0603）。
}
