use datafusion::execution::context::SessionContext;
use datafusion::prelude::ParquetReadOptions;

#[tokio::main]
async fn main()  -> datafusion::error::Result<()> {

    stress_datafusion().await?;

    Ok(())
}

async fn stress_datafusion() -> datafusion::error::Result<()> {
    let ctx = SessionContext::new();
    ctx.register_parquet("users","./data/users_shorten.parquet", ParquetReadOptions::default()).await?;

    ctx.sql("
WITH RECURSIVE string_growth AS (
    SELECT user_id, email as concat_string, 1 as level
    FROM users
    UNION ALL
    SELECT sg.user_id, sg.concat_string || sg.concat_string, sg.level + 1
    FROM string_growth sg
    WHERE sg.level < 500 -- Limited depth
)
SELECT * FROM string_growth;
")
        .await?.show().await?;

    Ok(())
}
