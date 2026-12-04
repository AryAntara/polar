use {
    crate::shared::contract::repository::RepositoryContract,
    sqlx::{
        AssertSqlSafe, Encode, FromRow, MySql, MySqlPool, QueryBuilder, Result, Type,
        mysql::MySqlRow,
    },
    std::marker::PhantomData,
};

pub trait Column {
    fn name(&self) -> &'static str;
}

pub trait Table: for<'r> FromRow<'r, MySqlRow> + Send + Unpin {
    const NAME: &'static str;
    type Col: Column;
}

pub struct Repository<T: Table> {
    db: MySqlPool,
    _table: PhantomData<T>,
}

impl<T> Repository<T>
where
    T: Table,
{
    pub async fn exists_with_keys<V>(&self, specs: &[(T::Col, V)]) -> Result<bool>
    where
        V: for<'q> Encode<'q, MySql> + Type<MySql> + Send,
    {
        let db = &self.db;
        if specs.is_empty() {
            return Ok(false);
        }

        let mut qb: QueryBuilder<MySql> = QueryBuilder::new("");
        let table = T::NAME;
        for (i, (col, value)) in specs.iter().enumerate() {
            let col = col.name();
            if i > 0 {
                qb.push(" UNION ALL ");
            }

            qb.push(format!(
                "SELECT '{col}' AS field FROM {table} WHERE {col} = "
            ));
            qb.push_bind(value);
        }

        qb.push(" LIMIT 1");

        Ok(qb
            .build_query_scalar::<String>()
            .fetch_optional(db)
            .await?
            .is_some())
    }
    pub async fn find_by<V>(&self, col: T::Col, val: V) -> sqlx::Result<Option<T>>
    where
        V: for<'q> Encode<'q, MySql> + Type<MySql> + Send,
    {
        let db = &self.db;
        let sql = format!("SELECT * FROM {} WHERE {} = ? LIMIT 1", T::NAME, col.name());
        sqlx::query_as::<_, T>(AssertSqlSafe(sql))
            .bind(val)
            .fetch_optional(db)
            .await
    }

    pub async fn exists<V>(&self, col: T::Col, val: V) -> sqlx::Result<bool>
    where
        V: for<'q> Encode<'q, MySql> + Type<MySql> + Send,
    {
        let db = &self.db;
        let sql = format!("SELECT 1 FROM {} WHERE {} = ? LIMIT 1", T::NAME, col.name());
        Ok(sqlx::query(AssertSqlSafe(sql))
            .bind(val)
            .fetch_optional(db)
            .await?
            .is_some())
    }
}

impl<T> RepositoryContract for Repository<T>
where
    T: Table,
{
    fn boot(db: MySqlPool) -> Self {
        Self {
            db,
            _table: PhantomData,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Column, Table};
    use macros::Table;

    #[allow(dead_code)]
    #[derive(sqlx::FromRow, Table)]
    #[table(name = "widgets")]
    struct Widget {
        id: i64,
        r#type: String,
    }

    #[test]
    fn table_derive_uses_the_raw_identifier_as_the_column_name() {
        assert_eq!(Widget::NAME, "widgets");
        assert_eq!(WidgetField::Type.name(), "type");
        assert_eq!(WidgetField::Id.name(), "id");
    }
}
