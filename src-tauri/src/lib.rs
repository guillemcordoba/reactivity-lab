mod commands;
mod events;

use std::path::PathBuf;

use chat_node::{Node, NodeConfig};
use tauri::Manager;
use tracing_subscriber::EnvFilter;

/// `DATA_DIR` and `NETWORK` let e2e tests run several instances side by side,
/// apart from any other instance on the machine or the LAN.
fn node_config(app: &tauri::App) -> anyhow::Result<NodeConfig> {
    let data_dir = match std::env::var_os("DATA_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => app.path().app_data_dir()?,
    };
    let network = std::env::var("NETWORK").unwrap_or_else(|_| "reactivity-lab".into());
    Ok(NodeConfig { data_dir, network })
}

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let builder = tauri::Builder::default();
    #[cfg(feature = "e2e")]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());
    builder
        .setup(|app| {
            let config = node_config(app)?;
            let node = tauri::async_runtime::block_on(Node::spawn(config))?;
            events::forward_all_events(app.handle(), &node);
            app.manage(node);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::my_profile,
            commands::set_my_profile,
            commands::chats,
            commands::create_chat,
            commands::join_chat,
            commands::leave_chat,
            commands::rename_chat,
            commands::messages,
            commands::message,
            commands::get_message_page,
            commands::get_messages,
            commands::create_message,
            commands::edit_message,
            commands::delete_message,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
