use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::schema::site_configs;

#[derive(Debug, Queryable, Selectable, Serialize, Identifiable)]
#[diesel(table_name = site_configs)]
pub struct SiteConfig {
    pub id: i32,
    pub key: String,
    pub value: String,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = site_configs)]
pub struct NewSiteConfig {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSiteConfigRequest {
    pub configs: Vec<ConfigItem>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ConfigItem {
    pub key: String,
    pub value: String,
}
