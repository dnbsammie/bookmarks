use app::models::Bookmark;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_bookmarks_page_lists_bookmarks(app: Application) -> laravel::Result<()> {
    Bookmark::factory().count(2).create().await?;

    app.get("/bookmarks")
        .await
        .assert_inertia()
        .component("Bookmarks/Index")
        .has("bookmarks")
        .has_count("bookmarks", 2);

    Ok(())
}

#[laravel::test]
async fn a_bookmark_can_be_created(app: Application) {
    app.post("/bookmarks")
        .form([
            ("title", "Laravel for Rust"),
            ("url", "https://laravel.com/rust/docs"),
            ("description", "Framework documentation"),
        ])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Bookmarks/Show")
        .flash("toast", "Bookmark created.");

    app.assert_database_has(
        "bookmarks",
        json!({
            "title": "Laravel for Rust",
            "url": "https://laravel.com/rust/docs",
            "description": "Framework documentation",
        }),
    )
    .await;
}

#[laravel::test]
async fn creating_a_bookmark_validates_its_fields(app: Application) {
    app.post("/bookmarks")
        .from("/bookmarks/create")
        .form([("title", ""), ("url", "")])
        .await
        .assert_redirect_back_with_errors(&["title", "url"]);
}

#[laravel::test]
async fn a_bookmark_can_be_shown(app: Application) -> laravel::Result<()> {
    let bookmark = Bookmark::factory().create().await?;

    app.get(format!("/bookmarks/{}", bookmark.id))
        .await
        .assert_inertia()
        .component("Bookmarks/Show")
        .equals("bookmark.id", bookmark.id)
        .equals("bookmark.title", &bookmark.title);

    Ok(())
}

#[laravel::test]
async fn a_bookmark_can_be_updated(app: Application) -> laravel::Result<()> {
    let bookmark = Bookmark::factory().create().await?;

    app.put(format!("/bookmarks/{}", bookmark.id))
        .form([
            ("title", "Updated title"),
            ("url", "https://example.com/updated"),
            ("description", ""),
        ])
        .await
        .assert_redirect_to(format!("/bookmarks/{}", bookmark.id));

    app.assert_database_has(
        "bookmarks",
        json!({ "id": bookmark.id, "title": "Updated title", "description": null }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_bookmark_can_be_deleted(app: Application) -> laravel::Result<()> {
    let bookmark = Bookmark::factory().create().await?;

    app.delete(format!("/bookmarks/{}", bookmark.id))
        .await
        .assert_redirect_to("/bookmarks");

    app.assert_database_missing("bookmarks", json!({ "id": bookmark.id }))
        .await;

    Ok(())
}
