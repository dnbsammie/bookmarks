use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::Bookmark;

#[laravel::input(fills = Bookmark)]
#[validate(anyone)]
pub struct StoreBookmark {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, url, max_length(2048))]
    pub url: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

#[laravel::input(fills = Bookmark)]
#[validate(anyone)]
pub struct UpdateBookmark {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, url, max_length(2048))]
    pub url: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let bookmarks = Bookmark::query().order_by(Bookmark::created_at.desc()).get().await?;

    Ok(inertia::render("Bookmarks/Index", props! { bookmarks }))
}

pub async fn create() -> Page {
    inertia::render("Bookmarks/Create", ())
}

pub async fn store(Valid(input): Valid<StoreBookmark>) -> laravel::Result<Redirect> {
    let bookmark = create!(Bookmark { ..input }).await?;

    inertia::flash("toast", "Bookmark created.")?;

    Ok(redirect!(crate::http::handlers::bookmarks::show, &bookmark))
}

pub async fn show(bookmark: Bookmark) -> Page {
    inertia::render("Bookmarks/Show", props! { bookmark })
}

pub async fn edit(bookmark: Bookmark) -> Page {
    inertia::render("Bookmarks/Edit", props! { bookmark })
}

pub async fn update(mut bookmark: Bookmark, Valid(input): Valid<UpdateBookmark>) -> laravel::Result<Redirect> {
    update!(bookmark { ..input }).await?;

    inertia::flash("toast", "Bookmark updated.")?;

    Ok(redirect!(crate::http::handlers::bookmarks::show, &bookmark))
}

pub async fn destroy(bookmark: Bookmark) -> laravel::Result<Redirect> {
    bookmark.delete().await?;

    inertia::flash("toast", "Bookmark deleted.")?;

    Ok(Redirect::to("/bookmarks"))
}
