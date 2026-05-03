use hnu_query::cas::login::CasToken;
use hnu_query::hdjw;
use hnu_query::hdjw::grade::Grade;
use hnu_query::hdjw::login::HdjwToken;

/// 登录成功后返回的数据（传给 LoginMessage）
#[derive(Debug, Clone)]
pub struct LoginSuccess {
    pub stu_id: String,
    pub cas_token: CasToken,
}

/// 异步登录：创建 CAS 令牌，通过获取教务令牌验证有效性
pub async fn do_login(stu_id: String, password: String) -> Result<LoginSuccess, String> {
    let mut cas_token = CasToken::new(&stu_id, &password);

    HdjwToken::acquire_by_cas_login(&mut cas_token)
        .await
        .map_err(|e| format!("统一认证失败: {}", e))?;

    Ok(LoginSuccess { stu_id, cas_token })
}

/// 异步获取成绩：重新获取教务令牌后查询 2025 学年第一学期成绩
pub async fn do_fetch_grades(mut cas_token: CasToken) -> Result<Vec<Grade>, String> {
    let hdjw_token = HdjwToken::acquire_by_cas_login(&mut cas_token)
        .await
        .map_err(|e| format!("获取教务令牌失败: {}", e))?;

    hdjw::get_grade(&hdjw_token, 2025, 1)
        .await
        .map_err(|e| format!("获取成绩失败: {}", e))
}
