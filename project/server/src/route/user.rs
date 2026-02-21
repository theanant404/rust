use axum::{
	extract::{Path, State},
	http::StatusCode,
	Json,
};
use futures::stream::TryStreamExt;
use mongodb::bson::{doc, oid::ObjectId, Document};
use serde::{Deserialize, Serialize};

use crate::route::auth::{ErrorResponse, UserDocument};

#[derive(Serialize)]
pub struct UserResponse {
	pub id: String,
	pub name: String,
	pub email: String,
}

#[derive(Serialize)]
pub struct UsersListResponse {
	pub users: Vec<UserResponse>,
	pub success: bool,
	pub status: u16,
	pub message: String,
}

#[derive(Serialize)]
pub struct UserItemResponse {
	pub user: UserResponse,
	pub success: bool,
	pub status: u16,
	pub message: String,
}

#[derive(Serialize)]
pub struct DeleteUserResponse {
	pub success: bool,
	pub status: u16,
	pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct EditUserInput {
	pub name: Option<String>,
	pub email: Option<String>,
	pub password: Option<String>,
}

fn map_user_response(user: UserDocument) -> UserResponse {
	UserResponse {
		id: user.id.map(|oid| oid.to_hex()).unwrap_or_default(),
		name: user.name,
		email: user.email,
	}
}

fn parse_object_id(id: &str) -> Result<ObjectId, (StatusCode, Json<ErrorResponse>)> {
	ObjectId::parse_str(id).map_err(|_| {
		(
			StatusCode::BAD_REQUEST,
			Json(ErrorResponse {
				message: "invalid user id".to_string(),
			}),
		)
	})
}

pub async fn get_all_users(
	State(state): State<crate::AppState>,
) -> Result<Json<UsersListResponse>, (StatusCode, Json<ErrorResponse>)> {
	let cursor = state.users.find(None, None).await.map_err(|err| {
		(
			StatusCode::INTERNAL_SERVER_ERROR,
			Json(ErrorResponse {
				message: format!("failed to fetch users: {err}"),
			}),
		)
	})?;

	let users: Vec<UserDocument> = cursor.try_collect().await.map_err(|err| {
		(
			StatusCode::INTERNAL_SERVER_ERROR,
			Json(ErrorResponse {
				message: format!("failed to read users: {err}"),
			}),
		)
	})?;

	let users = users.into_iter().map(map_user_response).collect();

	Ok(Json(UsersListResponse {
		users,
		success: true,
		status: 200,
		message: "Users fetched successfully".to_string(),
	}))
}

pub async fn get_user_by_id(
	State(state): State<crate::AppState>,
	Path(id): Path<String>,
) -> Result<Json<UserItemResponse>, (StatusCode, Json<ErrorResponse>)> {
	let object_id = parse_object_id(&id)?;

	let user = state
		.users
		.find_one(doc! { "_id": object_id }, None)
		.await
		.map_err(|err| {
			(
				StatusCode::INTERNAL_SERVER_ERROR,
				Json(ErrorResponse {
					message: format!("failed to fetch user: {err}"),
				}),
			)
		})?;

	let user = match user {
		Some(user) => user,
		None => {
			return Err((
				StatusCode::NOT_FOUND,
				Json(ErrorResponse {
					message: "user not found".to_string(),
				}),
			));
		}
	};

	Ok(Json(UserItemResponse {
		user: map_user_response(user),
		success: true,
		status: 200,
		message: "User fetched successfully".to_string(),
	}))
}

pub async fn delete_user(
	State(state): State<crate::AppState>,
	Path(id): Path<String>,
) -> Result<Json<DeleteUserResponse>, (StatusCode, Json<ErrorResponse>)> {
	let object_id = parse_object_id(&id)?;

	let result = state
		.users
		.delete_one(doc! { "_id": object_id }, None)
		.await
		.map_err(|err| {
			(
				StatusCode::INTERNAL_SERVER_ERROR,
				Json(ErrorResponse {
					message: format!("failed to delete user: {err}"),
				}),
			)
		})?;

	if result.deleted_count == 0 {
		return Err((
			StatusCode::NOT_FOUND,
			Json(ErrorResponse {
				message: "user not found".to_string(),
			}),
		));
	}

	Ok(Json(DeleteUserResponse {
		success: true,
		status: 200,
		message: "User deleted successfully".to_string(),
	}))
}

pub async fn edit_user(
	State(state): State<crate::AppState>,
	Path(id): Path<String>,
	Json(payload): Json<EditUserInput>,
) -> Result<Json<UserItemResponse>, (StatusCode, Json<ErrorResponse>)> {
	let object_id = parse_object_id(&id)?;

	let mut updates = Document::new();

	if let Some(name) = payload.name {
		let trimmed = name.trim();
		if !trimmed.is_empty() {
			updates.insert("name", trimmed.to_string());
		}
	}

	if let Some(email) = payload.email {
		let trimmed = email.trim().to_string();
		if !trimmed.is_empty() {
			let existing_user = state
				.users
				.find_one(doc! { "email": trimmed.clone() }, None)
				.await
				.map_err(|err| {
					(
						StatusCode::INTERNAL_SERVER_ERROR,
						Json(ErrorResponse {
							message: format!("failed to validate email: {err}"),
						}),
					)
				})?;

			if let Some(existing_user) = existing_user {
				if existing_user.id != Some(object_id) {
					return Err((
						StatusCode::CONFLICT,
						Json(ErrorResponse {
							message: format!("user already exists with email: {}", trimmed),
						}),
					));
				}
			}

			updates.insert("email", trimmed);
		}
	}

	if let Some(password) = payload.password {
		let trimmed = password.trim();
		if !trimmed.is_empty() {
			updates.insert("password", trimmed.to_string());
		}
	}

	if updates.is_empty() {
		return Err((
			StatusCode::BAD_REQUEST,
			Json(ErrorResponse {
				message: "provide at least one non-empty field to update".to_string(),
			}),
		));
	}

	let result = state
		.users
		.update_one(doc! { "_id": object_id }, doc! { "$set": updates }, None)
		.await
		.map_err(|err| {
			(
				StatusCode::INTERNAL_SERVER_ERROR,
				Json(ErrorResponse {
					message: format!("failed to update user: {err}"),
				}),
			)
		})?;

	if result.matched_count == 0 {
		return Err((
			StatusCode::NOT_FOUND,
			Json(ErrorResponse {
				message: "user not found".to_string(),
			}),
		));
	}

	let updated_user = state
		.users
		.find_one(doc! { "_id": object_id }, None)
		.await
		.map_err(|err| {
			(
				StatusCode::INTERNAL_SERVER_ERROR,
				Json(ErrorResponse {
					message: format!("failed to fetch updated user: {err}"),
				}),
			)
		})?;

	let updated_user = match updated_user {
		Some(user) => user,
		None => {
			return Err((
				StatusCode::NOT_FOUND,
				Json(ErrorResponse {
					message: "user not found".to_string(),
				}),
			));
		}
	};

	Ok(Json(UserItemResponse {
		user: map_user_response(updated_user),
		success: true,
		status: 200,
		message: "User updated successfully".to_string(),
	}))
}
