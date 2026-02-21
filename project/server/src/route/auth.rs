use axum::{
	extract::State,
	http::StatusCode,
	Json,
};
use mongodb::bson::{doc, oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateUserInput {
	pub name: String,
	pub email: String,
	pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserDocument {
	#[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
	pub id: Option<ObjectId>,
	pub name: String,
	pub email: String,
	pub password: String,
	pub created_at: DateTime,
}

#[derive(Serialize)]
pub struct CreateUserResponse {
	pub id: String,
	pub name: String,
	pub email: String,
    pub success: bool,
    pub status: u16,
    pub message: String,
}

#[derive(Serialize)]
pub struct ErrorResponse {
	pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginInput {
	pub email: String,
	pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
	pub id: String,
	pub name: String,
	pub email: String,
	pub success: bool,
	pub status: u16,
	pub message: String,
}

pub async fn create_user(
	State(state): State<crate::AppState>,
	Json(payload): Json<CreateUserInput>,
) -> Result<(StatusCode, Json<CreateUserResponse>), (StatusCode, Json<ErrorResponse>)> {
    // println!("Received create user request: {:?}", payload);
	if payload.name.trim().is_empty() || payload.email.trim().is_empty() || payload.password.trim().is_empty() {
		return Err((
			StatusCode::BAD_REQUEST,
			Json(ErrorResponse {
				message: "name, email and password are required".to_string(),
			}),
		));
	}

	let response_name = payload.name.clone();
	let response_email = payload.email.clone();

	let existing_user = state
		.users
		.find_one(doc! { "email": response_email.clone() }, None)
		.await
		.map_err(|err| {
			(
				StatusCode::INTERNAL_SERVER_ERROR,
				Json(ErrorResponse {
					message: format!("failed to check existing user: {err}"),
				}),
			)
		})?;

	if existing_user.is_some() {
		return Err((
			StatusCode::CONFLICT,
			Json(ErrorResponse {
				message: format!("user already exists with email: {}", response_email),
			}),
		));
	}

	let user = UserDocument {
		id: None,
		name: payload.name,
		email: payload.email,
		password: payload.password,
		created_at: DateTime::now(),
	};
    // println!("Inserting user into database: {:?}", user);
	let result = state
		.users
		.insert_one(user, None)
		.await
		.map_err(|err| {
			(
				StatusCode::INTERNAL_SERVER_ERROR,
				Json(ErrorResponse {
					message: format!("failed to insert user: {err}"),
				}),
			)
		})?;

	let inserted_id = result
		.inserted_id
		.as_object_id()
		.map(|oid| oid.to_hex())
		.unwrap_or_else(|| result.inserted_id.to_string());

	Ok((
		StatusCode::CREATED,
		Json(CreateUserResponse {
			id: inserted_id,
			name: response_name,
			email: response_email,
            success: true,
            status: 201,
            message: "User created successfully".to_string(),
		}),
	))
}

pub async fn login_user(
	State(state): State<crate::AppState>,
	Json(payload): Json<LoginInput>,
) -> Result<(StatusCode, Json<LoginResponse>), (StatusCode, Json<ErrorResponse>)> {
	if payload.email.trim().is_empty() || payload.password.trim().is_empty() {
		return Err((
			StatusCode::BAD_REQUEST,
			Json(ErrorResponse {
				message: "email and password are required".to_string(),
			}),
		));
	}

	let user = state
		.users
		.find_one(doc! { "email": payload.email.clone() }, None)
		.await
		.map_err(|err| {
			(
				StatusCode::INTERNAL_SERVER_ERROR,
				Json(ErrorResponse {
					message: format!("failed to login user: {err}"),
				}),
			)
		})?;

	let user = match user {
		Some(u) => u,
		None => {
			return Err((
				StatusCode::UNAUTHORIZED,
				Json(ErrorResponse {
					message: "invalid email or password".to_string(),
				}),
			));
		}
	};

	if user.password != payload.password {
		return Err((
			StatusCode::UNAUTHORIZED,
			Json(ErrorResponse {
				message: "invalid email or password".to_string(),
			}),
		));
	}

	Ok((
		StatusCode::OK,
		Json(LoginResponse {
			id: user.id.map(|oid| oid.to_hex()).unwrap_or_default(),
			name: user.name,
			email: user.email,
			success: true,
			status: 200,
			message: "Login successful".to_string(),
		}),
	))
}
