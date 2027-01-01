//! JSON API under `/api/v1`.

mod about;
mod account;
pub(crate) mod areas;
mod backups;
mod bridges;
mod brokers;
mod cards;
mod copies;
mod devices;
mod discovery;
mod events;
mod history;
mod load;
mod panel_data;
mod screens;
mod setup;
mod update;
mod writeback;

use std::collections::BTreeMap;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode, header},
    middleware,
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post, put},
};
use otc_core::{Driver, DriverInfo};

use crate::{
    App,
    auth::{Engineer, Viewer},
    demo::{self, DemoAction, DemoDevice},
    error::ApiResult,
    live, web,
};

pub(crate) use setup::prepare_storage;

/// Floor plans are photos or exports of drawings; everything else is small.
const PLAN_LIMIT: usize = 20 * 1024 * 1024;
/// Project archives of large lines reach several hundred megabytes.
const IMPORT_LIMIT: usize = 4 * 1024 * 1024 * 1024;

pub fn router(app: App) -> Router {
    let api = Router::new()
        .route("/state", get(setup::state))
        .route("/setup", post(setup::setup))
        .route("/auth/login", post(account::login))
        .route("/auth/logout", post(account::logout))
        .route("/auth/password", post(account::change_own_password))
        .route("/users", get(account::list).post(account::create))
        .route(
            "/users/{id}",
            patch(account::update).delete(account::remove),
        )
        .route("/users/{id}/password", post(account::set_password))
        .route("/recovery-code", post(account::new_recovery_code))
        .route("/library", get(library))
        .route("/drivers", get(drivers))
        .route("/formats", get(formats))
        .route("/areas", get(areas::list).post(areas::create))
        .route("/areas/{id}", patch(areas::rename).delete(areas::remove))
        .route(
            "/areas/{id}/plan",
            put(areas::set_plan)
                .layer(DefaultBodyLimit::max(PLAN_LIMIT))
                .patch(areas::resize_plan)
                .delete(areas::remove_plan),
        )
        .route("/plans/{hash}", get(areas::plan))
        .route("/devices", get(devices::list).post(devices::create))
        .route("/devices/test", post(devices::test))
        .route("/brokers/search", post(brokers::search))
        .route("/discovery", post(discovery::search))
        .route("/discovery/networks", get(discovery::networks))
        .route(
            "/devices/{id}",
            get(devices::one)
                .put(devices::update)
                .delete(devices::remove),
        )
        .route("/devices/{id}/password", put(devices::set_password))
        .route("/devices/{id}/check", post(devices::check))
        .route("/devices/{id}/samples", get(devices::samples))
        .route("/devices/{id}/io", get(devices::io))
        .route(
            "/devices/{id}/versions",
            get(history::list)
                .post(history::import)
                .layer(DefaultBodyLimit::max(IMPORT_LIMIT)),
        )
        .route("/devices/{id}/backup", post(backups::start))
        .route("/devices/{id}/automatic", put(backups::automatic))
        .route("/devices/{id}/settle", post(backups::settle))
        .route("/devices/{id}/watches", post(backups::add_watch))
        .route("/devices/{id}/load", get(load::look).post(load::start))
        .route("/devices/{id}/load/settings", get(load::settings))
        .route("/devices/{id}/load/restart", post(load::restart))
        .route("/devices/{id}/load/stop", post(load::stop))
        .route("/devices/{id}/running", get(load::running))
        .route("/load/trust", get(load::trust))
        .route("/load/library", get(load::library))
        .route(
            "/devices/{id}/screen",
            get(screens::one).put(screens::set).delete(screens::reset),
        )
        .route("/devices/{id}/screen/check", post(screens::check))
        .route("/devices/{id}/screen/live", get(screens::live))
        .route("/devices/{id}/screen/seats/{seat}", delete(screens::stop))
        .route("/screens/{id}/replay", get(screens::replay))
        .route(
            "/screens/policy",
            get(screens::policy).put(screens::set_policy),
        )
        .route("/cards", get(cards::list))
        .route("/cards/{disk}", get(cards::look))
        .route(
            "/devices/{id}/card-images",
            get(cards::images).post(cards::upload),
        )
        .route("/devices/{id}/card-images/copy", post(cards::copy))
        .route(
            "/devices/{id}/card-images/computer",
            post(cards::of_computer),
        )
        .route("/card-images/{id}", patch(cards::update))
        .route("/card-images/{id}/file", get(cards::file))
        .route("/card-images/{id}/write", post(cards::write))
        .route("/versions/{id}", get(history::one).patch(history::update))
        .route("/versions/{id}/compare/{older}", get(history::compared))
        .route("/versions/{id}/text", get(history::text))
        .route("/versions/{id}/file", get(history::file))
        .route("/versions/{id}/zip", get(history::zip))
        .route("/backups", get(backups::states))
        .route(
            "/backups/policy",
            get(backups::policy).put(backups::set_policy),
        )
        .route("/jobs", get(backups::job_list))
        .route("/jobs/{id}/stop", post(cards::stop))
        .route("/copies", get(copies::list).post(copies::create))
        .route("/copies/test", post(copies::test))
        .route("/copies/{id}", put(copies::update).delete(copies::remove))
        .route("/copies/{id}/start", post(copies::start))
        .route("/copies/{id}/check", post(copies::check))
        .route("/devices/{id}/copies", get(copies::of_device))
        .route("/restore", get(copies::restore_state).post(copies::restore))
        .route("/restore/look", post(copies::look))
        .route("/restore/stop", post(copies::stop_restore))
        .route(
            "/devices/{id}/data",
            get(panel_data::one).put(panel_data::set),
        )
        .route("/devices/{id}/data/test", post(panel_data::test))
        .route("/devices/{id}/data/fetch", post(panel_data::fetch))
        .route("/devices/{id}/data/files", get(panel_data::files))
        .route("/data-files/{id}", get(panel_data::file))
        .route("/data-contents/{id}/text", get(panel_data::text))
        .route("/data-contents/{id}/file", get(panel_data::download))
        .route("/watches", get(backups::watch_list))
        .route("/watches/{id}", delete(backups::remove_watch))
        .route("/network", get(bridges::network).put(bridges::set_network))
        .route("/bridges", get(bridges::list).post(bridges::create))
        .route("/bridges/{id}", delete(bridges::remove))
        .route("/bridge/work", get(bridges::work))
        .route(
            "/versions/{id}/restore",
            get(writeback::look).post(writeback::start),
        )
        .route("/bridge/tools", put(bridges::offer))
        .route("/bridge/runs/{id}/step", post(bridges::step))
        .route("/bridge/runs/{id}/missing", post(bridges::missing_of_run))
        .route("/bridge/runs/{id}/files/{sha256}", get(bridges::run_file))
        .route("/bridge/runs/{id}/image", put(bridges::run_image))
        .route("/bridge/runs/{id}/end", post(bridges::end))
        .route("/bridge/watches/{id}/state", post(bridges::state))
        .route("/bridge/watches/{id}/missing", post(bridges::missing))
        .route("/bridge/watches/{id}/version", post(bridges::version))
        .route(
            "/bridge/blobs/{sha256}",
            put(bridges::blob).layer(DefaultBodyLimit::max(IMPORT_LIMIT)),
        )
        .route("/placements", get(devices::placements).post(devices::place))
        .route("/status", get(devices::statuses))
        .route("/ways", get(devices::lost_ways))
        .route("/events", get(events::list))
        .route("/events/ack", post(events::acknowledge))
        .route("/audit", get(events::audit_list))
        .route("/audit/verify", get(events::audit_verify))
        .route("/demo", get(demo_list).post(demo_install))
        .route("/demo/{host}", post(demo_act))
        .route("/about", get(about::look))
        .route("/about/licences/{which}", get(about::licence))
        .route("/update", get(update::look))
        .route("/update/settings", put(update::set))
        .route("/update/check", post(update::check))
        .route("/update/install", post(update::install))
        .route("/update/stop", post(update::stop))
        .route("/live", get(live::upgrade))
        .layer(DefaultBodyLimit::max(1024 * 1024));
    Router::new()
        .nest("/api/v1", api)
        .route(crate::load::FILE_ROUTE, get(load::file))
        .fallback(web::ui)
        .layer(middleware::from_fn(web::protect))
        .with_state(app)
}

async fn library(State(app): State<App>, _: Viewer, headers: HeaderMap) -> Response {
    let same = headers
        .get(header::IF_NONE_MATCH)
        .is_some_and(|v| v.as_bytes() == app.library.etag.as_bytes());
    let tag = [
        (header::ETAG, app.library.etag.clone()),
        (header::CACHE_CONTROL, "private, no-cache".into()),
    ];
    if same {
        return (StatusCode::NOT_MODIFIED, tag).into_response();
    }
    (
        tag,
        [(header::CONTENT_TYPE, "application/json")],
        app.library.json.clone(),
    )
        .into_response()
}

async fn drivers(_: Viewer) -> Json<Vec<DriverInfo>> {
    let own = otc_drivers::all();
    let all = own.iter().map(|d| d.info());
    // It only fetches and loads programs, so it is never the first way to a device.
    Json(all.chain([crate::tools::ToolDriver.info()]).collect())
}

/// Names of the file formats by their id.
async fn formats(_: Viewer) -> Json<BTreeMap<&'static str, &'static str>> {
    Json(otc_formats::names().collect())
}

async fn demo_list(State(app): State<App>, _: Viewer) -> Json<Vec<DemoDevice>> {
    Json(demo::list(&app))
}

async fn demo_install(State(app): State<App>, Engineer(user): Engineer) -> ApiResult<StatusCode> {
    demo::install(&app).await?;
    app.db
        .run(move |c| {
            otc_store::audit(c, &user.username, "demo.install", "", serde_json::json!({}))
        })
        .await?;
    app.publish(live::Live::Inventory);
    Ok(StatusCode::NO_CONTENT)
}

async fn demo_act(
    State(app): State<App>,
    _: Engineer,
    Path(host): Path<String>,
    Json(action): Json<DemoAction>,
) -> ApiResult<StatusCode> {
    demo::act(&app, &host, action)?;
    if action == DemoAction::EditRecipe {
        let host = host.clone();
        app.db.run(move |c| otc_store::want_data(c, &host)).await?;
    }
    if action == DemoAction::EditProgram {
        // The demonstration should not have to wait for the usual pause between two looks.
        app.db
            .run(move |c| {
                for d in otc_store::devices(c)?.iter().filter(|d| d.host == host) {
                    otc_store::check_soon(c, &d.id)?;
                }
                Ok(())
            })
            .await?;
    }
    Ok(StatusCode::NO_CONTENT)
}
