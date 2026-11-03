use sqlx::{MySql, Pool, QueryBuilder};
use std::collections::HashMap;

pub async fn find_taken(
    db: &Pool<MySql>,
    table: &'static str,
    specs: &[(&'static str, &str)], // (col, val)
) -> Result<Vec<&'static str>, sqlx::Error> {
    if specs.is_empty() {
        return Ok(vec![]);
    }

    let mut qb: QueryBuilder<MySql> = QueryBuilder::new("");
    for (i, (col, value)) in specs.iter().enumerate() {
        if i > 0 {
            qb.push(" UNION ALL ");
        }

        qb.push(format!(
            "SELECT '{col}' AS field FROM {table} WHERE {col} = "
        ));
        qb.push_bind(*value);
    }

    let rows: Vec<(String,)> = qb.build_query_as().fetch_all(db).await?;

    Ok(specs
        .iter()
        .map(|(col, _)| *col)
        .filter(|col| rows.iter().any(|(f,)| f == col))
        .collect())
}
