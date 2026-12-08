use laravel::view::{View, data, view};

pub async fn index() -> View {
    view("public.home", data! {})
}
