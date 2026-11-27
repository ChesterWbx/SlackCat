#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod browser;
mod books;
mod crypto;
mod llm;
mod paths;
mod reading;
mod store;
mod tray;
mod words;
mod window;
mod zhihu;
mod zhihu_session;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .invoke_handler(tauri::generate_handler![
            zhihu::zhihu_hot,
            zhihu::save_zhihu_cookie,
            zhihu::zhihu_status,
            zhihu_session::zhihu_login,
            zhihu_session::zhihu_sync,
            zhihu_session::zhihu_read_cookie,
            zhihu_session::zhihu_hide_login,
            browser::open_url,
            browser::open_path,
            llm::llm_config,
            llm::save_llm_config,
            llm::llm_chat,
            llm::llm_chat_stream,
            llm::llm_story,
            llm::llm_tell_story,
            llm::llm_random_story,
            store::stories_batch,
            store::stories_counts,
            store::story_load,
            store::story_related,
            store::stories_replenish,
            words::words_preview,
            words::words_import,
            words::words_create_book,
            words::words_template,
            words::words_save_template,
            words::words_library,
            words::words_list,
            words::words_favorites,
            words::words_today,
            words::words_mark,
            words::words_config,
            words::words_set_daily_book,
            words::words_stats,
            words::words_mastered_list,
            words::words_unmaster,
            words::words_quiz,
            words::words_quiz_answer,
            words::words_study_seconds,
            words::words_add_study_seconds,
            words::words_daily_counts,
            reading::reading_list,
            reading::reading_lookup,
            reading::reading_resolve,
            books::books_list,
            books::book_load,
            books::books_story_favorites,
            books::books_story_favorite,
            books::books_story_unfavorite,
            books::favorites_all,
            books::favorites_remove,
            paths::paths_info,
            paths::set_data_dir
        ])
        .setup(|app| {
            paths::init(app.handle());
            store::init(app.handle());
            books::seed(app.handle());
            words::init(app.handle());
            zhihu_session::spawn_auto_renew(app.handle().clone());
            tray::init(app)?;
            if let Err(error) = window::show_reader(app.handle()) {
                eprintln!("failed to open reader window: {error}");
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running slackCat");
}
