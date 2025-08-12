use tauri::{AppHandle, command, Runtime};

use crate::models::*;
use crate::Result;
use crate::XcodeIntercomExt;

#[command]
pub(crate) async fn ping<R: Runtime>(
    app: AppHandle<R>,
    payload: PingRequest,
) -> Result<PingResponse> {
    app.xcode_intercom().ping(payload)
}
