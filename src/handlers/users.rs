use actix_web::{post, web, HttpResponse, Responder};
use diesel::{prelude::*, Insertable};
use serde::Deserialize;
use uuid::Uuid;
use anyhow::Error;

use crate::db::DbPool;
use crate::models::User;
use crate::schema::users;

#[derive(Debug, Deserialize)]
pub struct SignupData {
    pub username: String,
    pub password: String,
    pub name: Option<String>,
    pub profile_image_url: Option<String>
}

#[derive(Debug, Deserialize)]
pub struct SigninData {
    pub username: String,
    pub password: String,
}

#[derive(Insertable)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub id: Uuid,
    pub username: String,
    pub password: String,
    pub name: Option<String>,
    pub profile_image_url: Option<String>
}

#[post("/signup")]
async fn signup(
    pool: web::Data<DbPool>,
    form: web::Json<SignupData>,
) -> impl Responder {
    let new_user = NewUser {
        id: Uuid::new_v4(),
        username: form.username.clone(),
        password: form.password.clone(),
        name: form.name.clone(),
        profile_image_url: form.profile_image_url.clone(),
    };
    
    let pool = pool.clone();
    let res = web::block(move || {
    let mut conn = pool.get()?;
        diesel::insert_into(users::table)
            .values(&new_user)
            .get_result::<User>(&mut conn)
            .map(|user| user.id)
            .map_err(Error::from)
    })
    .await;

    match res {
        Ok(inner_res) => {
            match inner_res {
                Ok(user_id) => {
                    HttpResponse::Created().json(serde_json::json!({ "id": user_id }))
                }
                Err(e) => {
                    eprintln!("DB insert error: {:?}", e);
                    HttpResponse::InternalServerError().json(serde_json::json!({ "error": format!("{}", e) }))
                }
            }
        }
        Err(e) => {
            eprintln!("Blocking thread error: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({ "error": format!("{}", e) }))
        }
    }

}




#[post("/signin")]
async fn signin(
    pool: web::Data<DbPool>,
    form: web::Json<SigninData>,
) -> Result<HttpResponse, actix_web::Error> {
    let pool_clone = pool.clone();
    let username = form.username.clone();
    let password = form.password.clone();

    let user: Result<User, anyhow::Error> = web::block(move || {
        let mut conn = pool_clone.get()?;  
        let user = users::table
            .filter(users::username.eq(&username))
            .filter(users::password.eq(&password))
            .first::<User>(&mut conn)
            .map_err(anyhow::Error::from)?;  

        Ok(user)  
    })
    .await
    .map_err(|e| actix_web::error::ErrorInternalServerError(e))?;

    Ok(HttpResponse::Ok().body("Signin success"))
}



pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(signup)
       .service(signin);
}
