use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Message, Clone, Serialize, Deserialize)]
pub enum MailRequest {
    List,
    Read(i64),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Letter {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub unread: bool,
}

#[derive(Message, Resource, Default, Clone, Serialize, Deserialize)]
pub struct Mailbox(pub Vec<Letter>);
