use hnu_query::cas::login::CasToken;

/// 认证会话，包含已登录的 CAS 令牌
#[derive(Debug, Clone)]
pub struct Session {
    pub stu_id: String,
    pub cas_token: CasToken,
}
