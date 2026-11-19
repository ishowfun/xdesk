use serde_json::json;

#[tokio::test]
async fn test_user_registration_and_login() {
    // 注册用户
    let client = reqwest::Client::new();
    let register_resp = client
        .post("http://localhost:8080/api/register")
        .json(&json!({
            "username": "integration_test_user",
            "password": "test123456",
            "email": "test@example.com"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(register_resp.status(), 200);
    let register_data: serde_json::Value = register_resp.json().await.unwrap();
    let token = register_data["token"].as_str().unwrap();
    assert!(!token.is_empty());

    // 登录
    let login_resp = client
        .post("http://localhost:8080/api/login")
        .json(&json!({
            "username": "integration_test_user",
            "password": "test123456"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(login_resp.status(), 200);
}

#[tokio::test]
async fn test_device_registration() {
    let client = reqwest::Client::new();

    // 先注册用户
    let register_resp = client
        .post("http://localhost:8080/api/register")
        .json(&json!({
            "username": "device_test_user",
            "password": "test123456"
        }))
        .send()
        .await
        .unwrap();

    let register_data: serde_json::Value = register_resp.json().await.unwrap();
    let token = register_data["token"].as_str().unwrap();

    // 注册设备
    let device_resp = client
        .post("http://localhost:8080/api/device/register")
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "device_name": "Test Device",
            "platform": "windows"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(device_resp.status(), 200);
    let device_data: serde_json::Value = device_resp.json().await.unwrap();

    let device_id = device_data["device_id"].as_str().unwrap();
    assert_eq!(device_id.len(), 9);

    let device_password = device_data["device_password"].as_str().unwrap();
    assert!(!device_password.is_empty());
}
