use chrono::{NaiveDate, NaiveDateTime};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::infrastructure::persistence::schema::users;
use crate::domain::entities::user::User;

#[derive(Queryable, Insertable, AsChangeset, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = users)]
pub struct UserDbModel {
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

impl From<&User> for UserDbModel {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            public_id: user.public_id,
            name: user.name.clone(),
            email: user.email.clone(),
            document: user.document.clone(),
            password: user.password.clone(),
            birthdate: user.birthdate,
            login_type: user.login_type.clone(),
            user_type: user.user_type.clone(),
            is_active: user.is_active,
            create_date: user.create_date,
            update_date: user.update_date,
            deletion_date: user.deletion_date,
        }
    }
}

impl From<UserDbModel> for User {
    fn from(model: UserDbModel) -> Self {
        Self {
            id: model.id,
            public_id: model.public_id,
            name: model.name,
            email: model.email,
            document: model.document,
            password: model.password,
            birthdate: model.birthdate,
            login_type: model.login_type,
            user_type: model.user_type,
            is_active: model.is_active,
            create_date: model.create_date,
            update_date: model.update_date,
            deletion_date: model.deletion_date,
        }
    }
}
