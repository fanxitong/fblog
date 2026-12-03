# 配方：模型与迁移

Loco 使用 Sea-ORM。结构由迁移拥有；实体**从数据库生成**，绝不手写。

## 新增模型

```sh
cargo loco generate model posts title:string! content:text published:bool user:references
cargo loco db migrate
```

这会写入迁移、执行它、重新生成 `src/models/_entities/posts.rs`，并创建 `src/models/posts.rs` 供你写代码。

### 字段 DSL

格式是 `field:spec`。后缀是正交标志：

| 后缀 | 含义 |
|---|---|
| *无* | 可空 |
| `!` | `NOT NULL` |
| `^` | 唯一**且**必填 |

基础类型：`string` `text` `int` `small_int` `big_int` `unsigned` `small_unsigned` `big_unsigned` `float` `double` `decimal` `money` `bool` `date` `date_time` `tstz` `time` `uuid` `json` `jsonb` `blob` `binary_len:N` `var_binary:N` `decimal_len:P:S` `enum:a,b,c` `array:inner`。

外键用 `references`，并**有意反转惯例**：

| 写法 | 含义 |
|---|---|
| `user:references` | 指向 `users` 的外键，`NOT NULL` |
| `user:references?` | 指向 `users` 的外键，可空 |
| `author:references:users` | 通过自定义列名指向 `users` 的外键 |

```sh
cargo loco generate model comments content:text! post:references user:references?
```

## 两个文件，以及该改哪一个

| 文件 | 所有者 | 规则 |
|---|---|---|
| `src/models/_entities/posts.rs` | 生成器 | **绝不手改**——从结构重新生成，改动会被清除 |
| `src/models/posts.rs` | 你 | 所有领域逻辑；从 `_entities` 重新导出 |

`src/models/posts.rs` 初始内容：

```rust
use loco_rs::prelude::*;
pub use super::_entities::posts::{self, ActiveModel, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}
```

## 代码放在哪里

**查询与创建 → `impl Model`。** Rails 会合成 `find_by_email`；Rust 逼你写出来，但准则相同——模型上有具名查询方法，而不是控制器里的裸查询。

```rust
impl Model {
    /// # 错误
    /// 文章不存在时返回 `ModelError::EntityNotFound`。
    pub async fn find_by_slug(db: &DatabaseConnection, slug: &str) -> ModelResult<Self> {
        posts::Entity::find()
            .filter(model::query::condition().eq(posts::Column::Slug, slug).build())
            .one(db)
            .await?
            .ok_or_else(|| ModelError::EntityNotFound)
    }
}
```

**状态变更 → `impl ActiveModel`**，消费 `self`，返回持久化后的 `Model`：

```rust
impl ActiveModel {
    pub async fn publish(mut self, db: &DatabaseConnection) -> ModelResult<Model> {
        self.published = ActiveValue::Set(true);
        self.published_at = ActiveValue::Set(Some(Local::now().into()));
        Ok(self.update(db).await?)
    }
}
```

调用方式：`post.into_active_model().publish(&ctx.db).await?`。

**多语句不变量需要事务。** 没有事务的先查后插是竞态，不是校验：

```rust
impl Model {
    pub async fn create_unique(db: &DatabaseConnection, slug: &str) -> ModelResult<Self> {
        let txn = db.begin().await?;
        if posts::Entity::find()
            .filter(model::query::condition().eq(posts::Column::Slug, slug).build())
            .one(&txn)
            .await?
            .is_some()
        {
            return Err(ModelError::EntityAlreadyExists {});
        }
        let post = posts::ActiveModel {
            slug: ActiveValue::set(slug.to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        txn.commit().await?;
        Ok(post)
    }
}
```

## 校验

`Validatable` 声明规则；`ActiveModelBehavior::before_save` 执行它们并填充派生字段。不要在处理器里重复规则。

有三部分，最常被漏掉的是第一部分：一个携带 `validator` crate 属性的普通结构体。`ActiveModel` 不能直接携带这些属性——它的字段是 `ActiveValue<T>` 而不是 `T`——这正是这层间接存在的原因。

```rust
use loco_rs::prelude::*;          // 引入 `Validate` 与 `Validatable`
use serde::Deserialize;

#[derive(Debug, Validate, Deserialize)]
pub struct Validator {
    #[validate(length(min = 2, message = "名称至少需要 2 个字符"))]
    pub name: String,
    #[validate(email(message = "邮箱格式无效"))]
    pub email: String,
}

impl Validatable for ActiveModel {
    fn validator(&self) -> Box<dyn Validate> {
        Box::new(Validator {
            name: self.name.as_ref().to_owned(),
            email: self.email.as_ref().to_owned(),
        })
    }
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        self.validate()?;
        if insert {
            let mut this = self;
            this.pid = ActiveValue::Set(Uuid::new_v4());
            return Ok(this);
        }
        Ok(self)
    }
}
```

`validate()` 失败会变成 `ModelError::Validation`，框架已经把它渲染为带逐字段消息的 **400**。处理器里没有需要捕获的东西——见 `endpoint.md`。该类型本身是 `validation::ModelValidationErrors`，不是 prelude 中的裸名字。

起始应用的 `src/models/users.rs` 是这三部分的可运行实例。

## 修改已有结构

永远不要编辑已经执行过的迁移。生成新的：

```sh
cargo loco generate migration AddViewsToPosts views:int!
cargo loco db migrate
cargo loco db entities        # 从新结构重新生成 _entities
```

## 命令

```sh
cargo loco db migrate      # 应用待执行迁移
cargo loco db entities     # 从当前结构重新生成 _entities/
cargo loco db reset        # 删除、重建、迁移（破坏性）
cargo loco db seed         # 加载种子数据
cargo loco db status
```
