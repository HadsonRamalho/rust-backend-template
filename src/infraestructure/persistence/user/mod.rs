use crate::domain::entities::user::User;
use crate::schema::users;
use chrono::{NaiveDate, NaiveDateTime};
use diesel::prelude::*;
use uuid::Uuid;

pub mod postgres_user_repo;

#[derive(Queryable, Insertable, AsChangeset)]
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
            birthdate: user.birthdate.clone(),
            login_type: user.login_type.clone(),
            user_type: user.user_type.clone(),
            is_active: user.is_active(),
            create_date: user.create_date.clone(),
            update_date: user.update_date.clone(),
            deletion_date: user.deletion_date.clone(),
        }
    }
}

impl From<UserDbModel> for User {
    fn from(db_model: UserDbModel) -> Self {
        Self {
            id: db_model.id,
            public_id: db_model.public_id,
            name: db_model.name,
            email: db_model.email,
            document: db_model.document,
            password: db_model.password,
            birthdate: db_model.birthdate,
            login_type: db_model.login_type,
            user_type: db_model.user_type,
            is_active: db_model.is_active,
            create_date: db_model.create_date,
            update_date: db_model.update_date,
            deletion_date: db_model.deletion_date,
        }
    }
}
