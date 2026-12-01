use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_redirects_to_bookmarks(app: Application) {
    app.get("/").await.assert_redirect_to("/bookmarks");
}
