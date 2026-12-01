use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Bookmark {
    pub id: i64,
    pub title: String,
    pub url: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Bookmark)]
pub struct BookmarkFactory;

impl BookmarkFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Bookmark> {
        create!(Bookmark {
            title: fake.sentence(),
            url: fake.url(),
            description: fake.paragraph(),
        })
    }
}
