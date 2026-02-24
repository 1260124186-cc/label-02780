use diesel::prelude::*;
use slug::slugify;

use crate::db::DbPool;
use crate::errors::AppResult;
use crate::models::category::*;
use crate::schema::categories;

pub fn list_categories(pool: &DbPool) -> AppResult<Vec<Category>> {
    let mut conn = pool.get()?;
    let cats = categories::table
        .order(categories::name.asc())
        .load::<Category>(&mut conn)?;
    Ok(cats)
}

pub fn get_category(pool: &DbPool, cat_id: i32) -> AppResult<Category> {
    let mut conn = pool.get()?;
    let cat = categories::table.find(cat_id).first::<Category>(&mut conn)?;
    Ok(cat)
}

pub fn create_category(pool: &DbPool, name: &str, description: Option<String>) -> AppResult<Category> {
    let mut conn = pool.get()?;
    let new_cat = NewCategory {
        name: name.to_string(),
        slug: slugify(name),
        description,
    };
    let cat = diesel::insert_into(categories::table)
        .values(&new_cat)
        .get_result::<Category>(&mut conn)?;
    Ok(cat)
}

pub fn update_category(pool: &DbPool, cat_id: i32, req: &UpdateCategory) -> AppResult<Category> {
    let mut conn = pool.get()?;
    diesel::update(categories::table.find(cat_id))
        .set(req)
        .execute(&mut conn)?;
    get_category(pool, cat_id)
}

pub fn delete_category(pool: &DbPool, cat_id: i32) -> AppResult<()> {
    let mut conn = pool.get()?;
    diesel::delete(categories::table.find(cat_id)).execute(&mut conn)?;
    Ok(())
}
