//! Measure where the game spends its time while it is played,
//! for the 'Run-time speed profile' page of the website.
//!
//! The game runs without a window: a player walks and jumps to the right through level 5,
//! for a fixed number of frames. Meanwhile, `pprof` samples what the game is doing.
//! This creates `docs/profile/flame_graph.svg`, and writes how long a frame takes
//! into `docs/run_time_speed_profile.md`.
//!
//! Run it with:
//!
//! ```text
//! cargo run --release --example profile
//! ```

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use std::time::{Duration, Instant};
use super_ardean_brothers::GamePlugin;
use super_ardean_brothers::app_state::AppState;
use super_ardean_brothers::game::{LevelNumber, LevelPath};
use super_ardean_brothers::level::level_path;

/// The number of frames that are measured
const FRAMES: usize = 3000;

/// The level that is played
const LEVEL: usize = 5;

/// The page of the website, with the markers between which the results are written
const PAGE: &str = "docs/run_time_speed_profile.md";
const START: &str = "<!-- The results start here -->";
const END: &str = "<!-- The results end here -->";

/// A game without a window, as in the tests
fn headless_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<TextureAtlasLayout>()
        .init_asset::<AudioSource>()
        .init_asset::<Mesh>()
        .init_asset::<ColorMaterial>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .add_plugins(GamePlugin);
    app.update();
    app
}

/// Play the level again, such as after the player died
fn play_level(app: &mut App) {
    app.insert_resource(LevelNumber(LEVEL));
    app.insert_resource(LevelPath(level_path(LEVEL).into()));
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    app.update();
}

/// Walk to the right, jumping now and then
fn press_keys(app: &mut App, frame: usize) {
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::ArrowRight);
    if frame % 60 < 20 {
        keys.press(KeyCode::Space);
    } else {
        keys.release(KeyCode::Space);
    }
}

fn main() {
    let mut app = headless_app();
    play_level(&mut app);
    let guard = pprof::ProfilerGuardBuilder::default()
        .frequency(1000)
        .blocklist(&["libc", "libgcc", "pthread", "vdso"])
        .build()
        .expect("the profiler can start");
    let mut durations = Vec::with_capacity(FRAMES);
    for frame in 0..FRAMES {
        if *app.world().resource::<State<AppState>>().get() != AppState::Playing {
            play_level(&mut app);
        }
        press_keys(&mut app, frame);
        let start = Instant::now();
        app.update();
        durations.push(start.elapsed());
    }
    let report = guard.report().build().expect("the profile can be reported");
    std::fs::create_dir_all("docs/profile").expect("the folder can be made");
    let file = std::fs::File::create("docs/profile/flame_graph.svg").expect("the file can be made");
    report
        .flamegraph(file)
        .expect("the flame graph can be drawn");

    let milliseconds: Vec<f64> = durations
        .iter()
        .map(|duration| duration.as_secs_f64() * 1000.0)
        .collect();
    let average = milliseconds.iter().sum::<f64>() / milliseconds.len() as f64;
    let mut sorted = milliseconds.clone();
    sorted.sort_by(f64::total_cmp);
    let median = sorted[sorted.len() / 2];
    let slowest = sorted[sorted.len() - 1];
    let results = format!(
        "{START}\n\n\
         | Measure | Value |\n\
         |---------|-------|\n\
         | Level | {LEVEL} |\n\
         | Frames | {FRAMES} |\n\
         | Average time per frame | {average:.3} milliseconds |\n\
         | Median time per frame | {median:.3} milliseconds |\n\
         | Slowest frame | {slowest:.3} milliseconds |\n\n\
         {END}"
    );
    let page = std::fs::read_to_string(PAGE).expect("the page exists");
    let before = page
        .split(START)
        .next()
        .expect("the page has a start marker");
    let after = page.split(END).nth(1).expect("the page has an end marker");
    std::fs::write(PAGE, format!("{before}{results}{after}")).expect("the page can be written");
    // For the history of how long a frame takes, per commit
    std::fs::write(
        "docs/profile/frame_times.json",
        format!("{{\"average\": {average}, \"median\": {median}, \"slowest\": {slowest}}}"),
    )
    .expect("the frame times can be written");
    println!("Average time per frame: {average:.3} milliseconds");
}
