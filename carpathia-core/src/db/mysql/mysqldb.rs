use crate::configuration::conf_enums::DbPool;
use crate::db::mysql::mysql_enums::MySqlObjectType;
use crate::db::mysql::mysql_structs::MySqlInfo;
use crate::return_values::carpathia_errors::CarpathiaError;
use crate::{configuration::carpathia_conf::CarpathiaConfig, db::traits::DatabaseQuerier};
use carpathia_adr::adr::abstract_db_repr::{
    ABSTRACT_DB_REPR_VERSION, AbstractAttribute, AbstractDbRepr, AbstractTableRepr, ObjectType,
};
use log::{debug, info};
pub(crate) struct MySqlQuerier;

const LIMIT: i32 = 1000;
const SCHEMA_QUERY: &str = r"
select
    concat(c.table_catalog, '::', c.table_schema, '::', c.table_name) as secure_namespace,
    c.table_catalog as database_name,
    c.table_schema,
    c.table_name,
    c.column_name,
    c.ordinal_position as column_position,
    -- Shows ENUM and SET values, otherwise the standard data type
    CASE 
        WHEN c.data_type IN ('enum', 'set') THEN c.column_type
        ELSE c.data_type
    END AS data_type,
    c.column_type,
    c.character_maximum_length,
    c.numeric_precision,
    c.numeric_scale,
    c.datetime_precision,
    CASE WHEN c.is_nullable = 'YES' 
        THEN 'is_nullable' 
        ELSE 'is_not_nullable'
    END AS is_nullable,
    c.column_default,
    c.extra,
    c.generation_expression,
    c.column_comment,
    t.table_type,   
    t.engine,
    t.table_collation,
    t.table_comment,
    case when tc.constraint_name = 'PRIMARY'
        then 'IS_PRIMARY'
        else 'IS_NOT_PRIMARY'
    end as is_identity,
    tc.constraint_name,
    tc.constraint_type,
    kcu.ordinal_position as constraint_column_position,
    kcu.position_in_unique_constraint,
    kcu.referenced_table_schema,
    kcu.referenced_table_name,
    kcu.referenced_column_name,
    rc.update_rule,
    rc.delete_rule,
    s.index_name,
    s.seq_in_index,
    s.non_unique,
    s.index_type,
    chk.check_clause
from information_schema.columns c
join information_schema.tables t
  on t.table_schema = c.table_schema
 and t.table_name = c.table_name
left join information_schema.key_column_usage kcu
  on kcu.table_schema = c.table_schema
 and kcu.table_name = c.table_name
 and kcu.column_name = c.column_name
left join information_schema.table_constraints tc
  on tc.constraint_schema = kcu.constraint_schema
 and tc.table_name = kcu.table_name
 and tc.constraint_name = kcu.constraint_name
left join information_schema.referential_constraints rc
  on rc.constraint_schema = tc.constraint_schema
 and rc.constraint_name = tc.constraint_name
left join information_schema.check_constraints chk
  on chk.constraint_schema = tc.constraint_schema
 and chk.constraint_name = tc.constraint_name
left join information_schema.statistics s
  on s.table_schema = c.table_schema
 and s.table_name = c.table_name
 and s.column_name = c.column_name
where c.table_schema not in
(
    'information_schema',
    'mysql',
    'performance_schema',
    'sys'
)
order by
    c.table_schema,
    c.table_name,
    c.ordinal_position,
    tc.constraint_name,
    s.index_name,
    s.seq_in_index
limit ?
offset ?
    ;
";

impl DatabaseQuerier for MySqlQuerier {
    async fn get_schema(config: &CarpathiaConfig) -> Result<AbstractDbRepr, CarpathiaError> {
        #[allow(unused_variables)]
        let mut table_info_map: std::collections::BTreeMap<String, AbstractTableRepr> =
            std::collections::BTreeMap::new();
        #[allow(unused_variables)]
        let mut view_info_map: std::collections::BTreeMap<String, AbstractTableRepr> =
            std::collections::BTreeMap::new();
        let mut offset = 0;
        let pool = match config.db_pool {
            DbPool::MySql(ref pool) => pool,
            _ => {
                return Err(CarpathiaError {
                    message: "Invalid database pool type for MySQL querier".to_string(),
                    error_type:
                        crate::return_values::carpathia_errors::ErrorNumber::InvalidPoolType,
                });
            }
        };
        let mut database_schema = String::new();
        let mut database_name = String::new();
        loop {
            let rows: Vec<MySqlInfo> = sqlx::query_as::<_, MySqlInfo>(SCHEMA_QUERY)
                .bind(LIMIT)
                .bind(offset)
                .fetch_all(pool)
                .await
                .map_err(|e| {
                    debug!("Error executing schema query: {e}");
                    CarpathiaError {
                        message: format!("Failed to execute schema query: {e}"),
                        error_type: crate::return_values::carpathia_errors::ErrorNumber::DatabaseConnectionError,
                    }
                })?;
            let num_rows = rows.len();
            (database_name, database_schema) = if let Some(first_row) = rows.first() {
                (
                    first_row.database_name.clone(),
                    first_row.table_schema.clone(),
                )
            } else {
                // If there are no rows, we can break the loop
                break;
            };
            debug!("Fetched {num_rows} rows from schema query with offset {offset}");
            for row in rows {
                let mysql_objet_type: MySqlObjectType = row
                    .table_type
                    .parse()
                    .unwrap_or(MySqlObjectType::Unknown(row.table_type.clone()));
                let object_type: ObjectType = mysql_objet_type.into();
                debug!("Processing row: {:#?}", row);
                let abstract_attribute: AbstractAttribute = (&row).into();
                let abstract_table: AbstractTableRepr = (&row).into();
                info!("{:#?}", abstract_attribute);
                match object_type {
                    ObjectType::BaseTable => {
                        add_to_object_map(
                            &mut table_info_map,
                            &row,
                            abstract_attribute,
                            abstract_table,
                        );
                    }
                    ObjectType::View => {
                        add_to_object_map(
                            &mut view_info_map,
                            &row,
                            abstract_attribute,
                            abstract_table,
                        );
                    }
                    _ => {
                        debug!(
                            "Skipping object with type {:?} and name {}",
                            object_type, row.table_name
                        );
                    }
                }
            }
            offset += LIMIT;
            if num_rows < LIMIT as usize {
                break;
            }
        }
        let abstract_db_repr = AbstractDbRepr {
            version: ABSTRACT_DB_REPR_VERSION.to_string(),
            database_name,
            schema: database_schema,
            tables: table_info_map,
            views: view_info_map,
        };
        Ok(abstract_db_repr)
    }
}

fn add_to_object_map(
    table_info_map: &mut std::collections::BTreeMap<String, AbstractTableRepr>,
    row: &MySqlInfo,
    abstract_attribute: AbstractAttribute,
    abstract_table: AbstractTableRepr,
) {
    table_info_map
        .entry(row.secure_namespace.clone())
        .or_insert(abstract_table);
    if let Some(attribute) = table_info_map
        .get_mut(&row.secure_namespace)
        .and_then(|table| table.attributes.get_mut(&row.column_name))
    {
        // If the attribute already exists, we might want to merge constraints or handle duplicates
        // For now, we will just log a warning and skip adding the duplicate attribute
        attribute.constraints.extend(abstract_attribute.constraints);
    } else {
        table_info_map
            .get_mut(&row.secure_namespace)
            .unwrap()
            .attributes
            .insert(row.column_name.clone(), abstract_attribute);
    }
}
