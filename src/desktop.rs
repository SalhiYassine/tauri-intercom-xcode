use serde::de::DeserializeOwned;
use tauri::{plugin::PluginApi, AppHandle, Runtime};

use crate::models::*;

pub fn init<R: Runtime, C: DeserializeOwned>(
  app: &AppHandle<R>,
  _api: PluginApi<R, C>,
) -> crate::Result<XcodeIntercom<R>> {
  Ok(XcodeIntercom(app.clone()))
}

/// Access to the xcode-intercom APIs.
pub struct XcodeIntercom<R: Runtime>(AppHandle<R>);

impl<R: Runtime> XcodeIntercom<R> {
  pub fn ping(&self, payload: PingRequest) -> crate::Result<PingResponse> {
    Ok(PingResponse {
      value: payload.value,
    })
  }
}
