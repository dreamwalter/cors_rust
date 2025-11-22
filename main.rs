use warp::Filter;
use warp::http::Method;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type Db = Arc<Mutex<HashMap<u32, User>>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct User {
    id: u32,
    name: String,
    email: String,
    age: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct CreateUserRequest {
    name: String,
    email: String,
    age: u32,
}

#[tokio::main]
async fn main() {
    // 初始化記憶體資料庫
    let db: Db = Arc::new(Mutex::new(HashMap::new()));
    
    // 加入一些測試資料
    let mut users = db.lock().unwrap();
    users.insert(1, User { id: 1, name: "王小明".to_string(), email: "wang@example.com".to_string(), age: 25 });
    users.insert(2, User { id: 2, name: "李小花".to_string(), email: "li@example.com".to_string(), age: 30 });
    drop(users);

    // CORS 設定
    let cors = warp::cors()
        .allow_origin("http://localhost:3000")
        .allow_headers(vec!["content-type", "authorization"])
        .allow_methods(vec![Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_credentials(true);

    // 資料庫共享狀態
    let db_filter = warp::any().map(move || db.clone());

    // API 路由
    let api = warp::path("api");

    // 取得所有用戶
    let get_users = api
        .and(warp::path("users"))
        .and(warp::get())
        .and(db_filter.clone())
        .and_then(get_all_users);

    // 根據 ID 取得用戶 - 修正路徑參數語法
    let get_user = api
        .and(warp::path("users"))
        .and(warp::path::param::<u32>())
        .and(warp::get())
        .and(db_filter.clone())
        .and_then(get_user_by_id);

    // 創建新用戶
    let create_user = api
        .and(warp::path("users"))
        .and(warp::post())
        .and(warp::body::json())
        .and(db_filter.clone())
        .and_then(create_new_user);

    // 更新用戶 - 修正路徑參數語法
    let update_user = api
        .and(warp::path("users"))
        .and(warp::path::param::<u32>())
        .and(warp::put())
        .and(warp::body::json())
        .and(db_filter.clone())
        .and_then(update_user_by_id);

    // 刪除用戶 - 修正路徑參數語法
    let delete_user = api
        .and(warp::path("users"))
        .and(warp::path::param::<u32>())
        .and(warp::delete())
        .and(db_filter.clone())
        .and_then(delete_user_by_id);

    // 健康檢查
    let health = api
        .and(warp::path("health"))
        .and(warp::get())
        .map(|| "API Server is running!");

    // 組合所有路由
    let routes = get_users
        .or(get_user)
        .or(create_user)
        .or(update_user)
        .or(delete_user)
        .or(health)
        .with(cors)
        .recover(handle_rejection);

    println!("🚀 Rust API 伺服器啟動在 http://localhost:8080");
    println!("📊 健康檢查: http://localhost:8080/api/health");
    println!("👥 用戶 API: http://localhost:8080/api/users");

    warp::serve(routes).run(([127, 0, 0, 1], 8080)).await;
}

// 處理函數
async fn get_all_users(db: Db) -> Result<impl warp::Reply, warp::Rejection> {
    let users = db.lock().unwrap();
    let users_vec: Vec<User> = users.values().cloned().collect();
    Ok(warp::reply::json(&users_vec))
}

async fn get_user_by_id(id: u32, db: Db) -> Result<impl warp::Reply, warp::Rejection> {
    let users = db.lock().unwrap();
    match users.get(&id) {
        Some(user) => Ok(warp::reply::json(user)),
        None => Err(warp::reject::not_found()),
    }
}

async fn create_new_user(data: CreateUserRequest, db: Db) -> Result<impl warp::Reply, warp::Rejection> {
    let mut users = db.lock().unwrap();
    let id = users.keys().max().unwrap_or(&0) + 1;
    let user = User {
        id,
        name: data.name,
        email: data.email,
        age: data.age,
    };
    users.insert(id, user.clone());
    Ok(warp::reply::json(&user))
}

async fn update_user_by_id(id: u32, data: CreateUserRequest, db: Db) -> Result<impl warp::Reply, warp::Rejection> {
    let mut users = db.lock().unwrap();
    if users.contains_key(&id) {
        let user = User {
            id,
            name: data.name,
            email: data.email,
            age: data.age,
        };
        users.insert(id, user.clone());
        Ok(warp::reply::json(&user))
    } else {
        Err(warp::reject::not_found())
    }
}

async fn delete_user_by_id(id: u32, db: Db) -> Result<impl warp::Reply, warp::Rejection> {
    let mut users = db.lock().unwrap();
    if users.remove(&id).is_some() {
        Ok(warp::reply::json(&format!("用戶 {} 已刪除", id)))
    } else {
        Err(warp::reject::not_found())
    }
}

async fn handle_rejection(err: warp::Rejection) -> Result<impl warp::Reply, warp::Rejection> {
    if err.is_not_found() {
        Ok(warp::reply::with_status(
            "資源不存在",
            warp::http::StatusCode::NOT_FOUND,
        ))
    } else {
        eprintln!("處理請求時發生錯誤: {:?}", err);
        Ok(warp::reply::with_status(
            "內部伺服器錯誤",
            warp::http::StatusCode::INTERNAL_SERVER_ERROR,
        ))
    }
}