use chrono::{NaiveDate, NaiveDateTime};
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct User {
    pub id: Uuid,
    pub public_id: i32,
    pub name: String,
    pub email: String,
    pub document: String,
    pub password: String,
    pub birthdate: NaiveDate,
    pub login_type: String,
    pub user_type: String,
    pub is_active: bool,
    pub create_date: NaiveDateTime,
    pub update_date: NaiveDateTime,
    pub deletion_date: Option<NaiveDateTime>,
}

impl User {
    pub fn is_active(&self) -> bool {
        self.is_active && self.deletion_date.is_none()
    }
}
