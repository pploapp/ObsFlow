use tokio::sync::mpsc;

use crate::event::Event;

pub type EventSender = mpsc::Sender<Event>;
pub type EventReceiver = mpsc::Receiver<Event>;

pub fn channel(buffer_size: usize) -> (EventSender, EventReceiver) {
    mpsc::channel(buffer_size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use serde_json::Value;
    use std::collections::HashMap;

    fn make_event() -> Event {
        Event {
            timestamp: Utc::now(),
            source: "test".to_string(),
            body: Value::Null,
            metadata: HashMap::new(),
        }
    }

    #[tokio::test]
    async fn test_channel_creation() {
        let (tx, mut rx) = channel(10);
        assert!(tx.send(make_event()).await.is_ok());
        let received = rx.recv().await;
        assert!(received.is_some());
    }

    #[tokio::test]
    async fn test_send_and_receive() {
        let (tx, mut rx) = channel(10);
        let event = make_event();
        tx.send(event.clone()).await.expect("send failed");
        let received = rx.recv().await.expect("receive failed");
        assert_eq!(received.source, event.source);
        assert_eq!(received.body, event.body);
    }

    #[tokio::test]
    async fn test_multiple_send_receive() {
        let (tx, mut rx) = channel(10);
        for i in 0..5 {
            let mut event = make_event();
            event.source = format!("source_{}", i);
            tx.send(event).await.expect("send failed");
        }

        for i in 0..5 {
            let received = rx.recv().await.expect("receive failed");
            assert_eq!(received.source, format!("source_{}", i));
        }
    }

    #[tokio::test]
    async fn test_channel_closed() {
        let (tx, rx) = channel(10);
        drop(rx);
        assert!(tx.send(make_event()).await.is_err());
    }

    #[tokio::test]
    async fn test_sender_dropped_receiver_gets_none() {
        let (tx, mut rx) = channel(10);
        drop(tx);
        let received = rx.recv().await;
        assert!(received.is_none());
    }
}
