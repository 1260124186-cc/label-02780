use diesel::prelude::*;
use slug::slugify;

use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::tag::*;
use crate::schema::tags;

pub fn list_tags(pool: &DbPool) -> AppResult<Vec<Tag>> {
    let mut conn = pool.get()?;
    let tag_list = tags::table
        .order(tags::name.asc())
        .load::<Tag>(&mut conn)?;
    Ok(tag_list)
}

pub fn get_tag(pool: &DbPool, tag_id: i32) -> AppResult<Tag> {
    let mut conn = pool.get()?;
    let tag = tags::table.find(tag_id).first::<Tag>(&mut conn)?;
    Ok(tag)
}

pub fn create_tag(pool: &DbPool, name: &str) -> AppResult<Tag> {
    let mut conn = pool.get()?;
    let new_tag = NewTag {
        name: name.to_string(),
        slug: slugify(name),
    };
    let tag = diesel::insert_into(tags::table)
        .values(&new_tag)
        .get_result::<Tag>(&mut conn)?;
    Ok(tag)
}

pub fn delete_tag(pool: &DbPool, tag_id: i32) -> AppResult<()> {
    let mut conn = pool.get()?;
    diesel::delete(tags::table.find(tag_id)).execute(&mut conn)?;
    Ok(())
}
