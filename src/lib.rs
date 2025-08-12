use tauri::{
  plugin::{Builder, TauriPlugin},
  Manager, Runtime,
};

pub use models::*;

#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;

mod commands;
mod error;
mod models;

pub use error::{Error, Result};

#[cfg(desktop)]
use desktop::XcodeIntercom;
#[cfg(mobile)]
use mobile::XcodeIntercom;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the xcode-intercom APIs.
pub trait XcodeIntercomExt<R: Runtime> {
  fn xcode_intercom(&self) -> &XcodeIntercom<R>;
}

impl<R: Runtime, T: Manager<R>> crate::XcodeIntercomExt<R> for T {
  fn xcode_intercom(&self) -> &XcodeIntercom<R> {
    self.state::<XcodeIntercom<R>>().inner()
  }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
  Builder::new("xcode-intercom")
    .invoke_handler(tauri::generate_handler![commands::ping])
    .setup(|app, api| {
      #[cfg(mobile)]
      let xcode_intercom = mobile::init(app, api)?;
      #[cfg(desktop)]
      let xcode_intercom = desktop::init(app, api)?;
      app.manage(xcode_intercom);
      Ok(())
    })
    .build()
}
