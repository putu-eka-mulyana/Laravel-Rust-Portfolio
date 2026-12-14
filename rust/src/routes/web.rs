use laravel::prelude::*;

use crate::http::handlers::{admin, admin_crud, company, downloads, images, portfolio, portfolio_csv};

pub fn routes(route: &mut Router) {
    route.get("/", portfolio::home);
    route.get("/view/{slug}", portfolio::view);
    route.get("/company/{company}", company::show);
    route.get("/admin", admin::login_page);
    route.post("/admin/login", admin::login);
    route.post("/admin/logout", admin::logout);
    route.get("/admin/dashboard", admin::dashboard);
    route.get("/cv/download", downloads::cv);
    route.get("/admin/portfolios/sample-csv", downloads::sample_csv);
    route.post("/admin/portfolios/import-csv", portfolio_csv::import);
    route.put("/admin/profile", admin_crud::update_profile);
    route.put("/admin/skills", admin_crud::update_skills);
    route.put("/admin/portfolios", admin_crud::update_portfolios);
    route.put("/admin/views", admin_crud::save_view);
    route.delete("/admin/views/{slug}", admin_crud::delete_view);
    route.post("/admin/uploads", images::upload);
    route.delete("/admin/uploads/{filename}", images::destroy);
    route.get("/uploads/{filename}", images::serve);
    route.fallback(async || laravel::abort(404));
}
