use crate::adr::abstract_db_repr::{
    AbstractAttribute, AbstractDbRepr, AbstractTableRepr, ObjectType, TableProperties,
};
/// This module contains the data structures used to pass data to Tera templates for generating code from an AbstractDbRepr.
/// The data structures are designed to be serializable with Serde, allowing them to be easily converted into a format that
/// Tera can work with. The main structure is `AdrTemplateData`, which holds the version of the database representation
/// and lists of tables and views.
/// The reason for having this data structure is because tera does not support BTreeMap and BTreeSet. But
/// having a deterministic order of data when executing templates is crucical.
/// Imagine your checking in the gnerated code into a git repo and each run produces the same but different - this would be a very nasty behavior.
/// That what this data sturcture prevents.
/// Now own might wonder, why not just using this data structure all throughout. And the reason is, it is very confortable
/// having BTreeMap when building the AbstractDbRepr.  
/// Or long story short, I'm lazy and like to use comfortable data structures and I do not have a better idea right now. But it
/// should get the job done.
///
use serde::Serialize;
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct AdrTemplateData<'a> {
    pub schema: &'a str,
    pub database_name: &'a str,
    pub version: &'a str,
    pub tables: Vec<TableTemplateData<'a>>,
    pub views: Vec<TableTemplateData<'a>>,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct TableTemplateData<'a> {
    pub schema: &'a str,
    pub database_name: &'a str,
    pub version: &'a str,
    pub object_type: &'a ObjectType,
    pub table_name: &'a str,
    pub u_table_name: &'a str,
    pub comment: Option<&'a str>,
    pub u_imports: Vec<&'a str>,
    pub table_properties: Vec<&'a TableProperties>,
    pub attributes: Vec<&'a AbstractAttribute>,
}

impl<'a> From<&'a AbstractDbRepr> for AdrTemplateData<'a> {
    fn from(adr: &'a AbstractDbRepr) -> Self {
        Self {
            schema: &adr.schema,
            database_name: &adr.database_name,
            version: &adr.version,
            tables: adr
                .tables
                .values()
                .map(|table| {
                    TableTemplateData::from((
                        adr.schema.as_str(),
                        adr.database_name.as_str(),
                        adr.version.as_str(),
                        table,
                    ))
                })
                .collect(),
            views: adr
                .views
                .values()
                .map(|view| {
                    TableTemplateData::from((
                        adr.schema.as_str(),
                        adr.database_name.as_str(),
                        adr.version.as_str(),
                        view,
                    ))
                })
                .collect(),
        }
    }
}

impl<'a> From<(&'a str, &'a str, &'a str, &'a AbstractTableRepr)> for TableTemplateData<'a> {
    fn from(
        (schema, database_name, version, table): (&'a str, &'a str, &'a str, &'a AbstractTableRepr),
    ) -> Self {
        Self {
            schema,
            database_name,
            version,
            object_type: &table.object_type,
            table_name: &table.table_name,
            u_table_name: &table.u_table_name,
            comment: table.comment.as_deref(),
            u_imports: table.u_imports.iter().map(|s| s.as_str()).collect(), // BTreeSet<String> → Vec<&str>
            attributes: table.attributes.values().collect(), // BTreeMap<String, AbstractAttribute> → Vec<&AbstractAttribute>
            table_properties: table.table_properties.iter().collect(),
        }
    }
}
