use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

pub async fn login() -> Page {
    inertia::render("auth/Login", props! {})
}

pub async fn admin_form() -> Page {
    inertia::render("auth/AdminForm", props! {})
}