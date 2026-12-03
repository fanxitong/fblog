//! 生成管理员密码哈希，用于 ADMIN_PASSWORD_HASH 环境变量。

use loco_rs::prelude::*;

/// `cargo loco task hash_password password:<明文>`
pub struct HashPassword;

#[async_trait]
impl Task for HashPassword {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "hash_password".to_string(),
            detail: "生成管理员密码哈希".to_string(),
        }
    }

    async fn run(&self, _ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let password = vars
            .cli_arg("password")
            .map_err(|_| loco_rs::Error::Message("缺少参数 password:<明文密码>".to_string()))?;
        let hashed = loco_rs::hash::hash_password(password)?;
        println!("ADMIN_PASSWORD_HASH={hashed}");
        Ok(())
    }
}
