use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use jni::JavaVM;
use jni::objects::{JObject, JString, JValue};
use tracing::{info, warn};

use super::checker::stream_download_to_file;

const FILE_PROVIDER_AUTHORITY: &str = "rw.umuryango.app.fileprovider";
const APK_MIME_TYPE: &str = "application/vnd.android.package-archive";
const FLAG_GRANT_READ_URI_PERMISSION: i32 = 0x0000_0001;
const FLAG_ACTIVITY_NEW_TASK: i32 = 0x1000_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AndroidInstallOutcome {
    Launched,
    PermissionRequired,
    ManualRequired,
}

pub trait AndroidUpdateBridge: Send + Sync {
    fn update_cache_dir(&self) -> Result<PathBuf, String>;
    fn install_apk(&self, apk_path: &Path) -> Result<AndroidInstallOutcome, String>;
    fn open_external_url(&self, url: &str) -> Result<(), String>;
}

static ANDROID_UPDATE_BRIDGE: OnceLock<Arc<dyn AndroidUpdateBridge>> = OnceLock::new();

pub fn register_android_update_bridge(bridge: Arc<dyn AndroidUpdateBridge>) -> bool {
    ANDROID_UPDATE_BRIDGE.set(bridge).is_ok()
}

pub fn open_external_url(url: &str) -> Result<(), String> {
    if let Some(bridge) = ANDROID_UPDATE_BRIDGE.get() {
        return bridge.open_external_url(url);
    }

    let ctx = ndk_context::android_context();
    let vm_ptr = ctx.vm();
    let activity_ptr = ctx.context();
    if vm_ptr.is_null() || activity_ptr.is_null() {
        return Err("Android context is unavailable".to_string());
    }

    let vm = unsafe { JavaVM::from_raw(vm_ptr.cast()) }
        .map_err(|e| format!("Failed to attach JavaVM: {e}"))?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|e| format!("Failed to attach JNI thread: {e}"))?;
    let activity = unsafe { JObject::from_raw(activity_ptr.cast()) };

    start_view_uri_intent(&mut env, &activity, "android.intent.action.VIEW", url)
}

fn start_view_uri_intent(
    env: &mut jni::JNIEnv<'_>,
    activity: &JObject<'_>,
    action: &str,
    uri_str: &str,
) -> Result<(), String> {
    let uri_jstr = env
        .new_string(uri_str)
        .map_err(|e| format!("JNI uri string failed: {e}"))?;
    let uri = env
        .call_static_method(
            "android/net/Uri",
            "parse",
            "(Ljava/lang/String;)Landroid/net/Uri;",
            &[JValue::Object(&uri_jstr)],
        )
        .map_err(|e| format!("Uri.parse failed: {e}"))?
        .l()
        .map_err(|e| format!("Uri.parse return invalid: {e}"))?;

    let action_jstr = env
        .new_string(action)
        .map_err(|e| format!("JNI action string failed: {e}"))?;
    let intent = env
        .new_object(
            "android/content/Intent",
            "(Ljava/lang/String;Landroid/net/Uri;)V",
            &[JValue::Object(&action_jstr), JValue::Object(&uri)],
        )
        .map_err(|e| format!("Failed to construct Intent: {e}"))?;

    env.call_method(
        &intent,
        "addFlags",
        "(I)Landroid/content/Intent;",
        &[JValue::Int(FLAG_ACTIVITY_NEW_TASK)],
    )
    .map_err(|e| format!("Intent.addFlags failed: {e}"))?;

    env.call_method(
        activity,
        "startActivity",
        "(Landroid/content/Intent;)V",
        &[JValue::Object(&intent)],
    )
    .map_err(|e| format!("Context.startActivity failed: {e}"))?;

    Ok(())
}

fn check_can_request_package_installs(env: &mut jni::JNIEnv<'_>, activity: &JObject<'_>) -> bool {
    let sdk_int = env
        .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")
        .and_then(|v| v.i())
        .unwrap_or(0);
    if sdk_int < 26 {
        return true;
    }
    let Ok(pm) = env
        .call_method(
            activity,
            "getPackageManager",
            "()Landroid/content/pm/PackageManager;",
            &[],
        )
        .and_then(|v| v.l())
    else {
        let _ = env.exception_clear();
        return true;
    };
    match env
        .call_method(&pm, "canRequestPackageInstalls", "()Z", &[])
        .and_then(|v| v.z())
    {
        Ok(allowed) => allowed,
        Err(_) => {
            let _ = env.exception_clear();
            true
        }
    }
}

fn resolve_android_update_dir() -> Result<PathBuf, String> {
    if let Some(bridge) = ANDROID_UPDATE_BRIDGE.get() {
        return bridge.update_cache_dir();
    }

    let ctx = ndk_context::android_context();
    let vm_ptr = ctx.vm();
    let activity_ptr = ctx.context();
    if vm_ptr.is_null() || activity_ptr.is_null() {
        return Err("Android context is unavailable".to_string());
    }

    let vm = unsafe { JavaVM::from_raw(vm_ptr.cast()) }
        .map_err(|e| format!("Failed to attach JavaVM: {e}"))?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|e| format!("Failed to attach JNI thread: {e}"))?;
    let activity = unsafe { JObject::from_raw(activity_ptr.cast()) };

    let cache_dir_obj = env
        .call_method(&activity, "getCacheDir", "()Ljava/io/File;", &[])
        .map_err(|e| format!("getCacheDir failed: {e}"))?
        .l()
        .map_err(|e| format!("getCacheDir return invalid: {e}"))?;

    let abs_path_obj = env
        .call_method(
            &cache_dir_obj,
            "getAbsolutePath",
            "()Ljava/lang/String;",
            &[],
        )
        .map_err(|e| format!("getAbsolutePath failed: {e}"))?
        .l()
        .map_err(|e| format!("getAbsolutePath return invalid: {e}"))?;

    let path_str: String = env
        .get_string(&JString::from(abs_path_obj))
        .map_err(|e| format!("Failed to decode cache path: {e}"))?
        .into();

    Ok(PathBuf::from(path_str).join("updates"))
}

fn launch_android_package_installer(apk_path: &Path) -> Result<AndroidInstallOutcome, String> {
    if let Some(bridge) = ANDROID_UPDATE_BRIDGE.get() {
        return bridge.install_apk(apk_path);
    }

    let ctx = ndk_context::android_context();
    let vm_ptr = ctx.vm();
    let activity_ptr = ctx.context();
    if vm_ptr.is_null() || activity_ptr.is_null() {
        return Err("Android context is unavailable".to_string());
    }

    let vm = unsafe { JavaVM::from_raw(vm_ptr.cast()) }
        .map_err(|e| format!("Failed to attach JavaVM: {e}"))?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|e| format!("Failed to attach JNI thread: {e}"))?;
    let activity = unsafe { JObject::from_raw(activity_ptr.cast()) };

    if !check_can_request_package_installs(&mut env, &activity) {
        let pkg_uri = format!(
            "package:{}",
            env!("CARGO_PKG_NAME").replace("umuryango_app", "rw.umuryango.app")
        );
        let package_uri = if let Ok(pkg_obj) = env
            .call_method(&activity, "getPackageName", "()Ljava/lang/String;", &[])
            .and_then(|v| v.l())
            && let Ok(pkg_str) = env.get_string(&JString::from(pkg_obj))
        {
            format!("package:{}", String::from(pkg_str))
        } else {
            let _ = env.exception_clear();
            pkg_uri
        };
        let _ = start_view_uri_intent(
            &mut env,
            &activity,
            "android.settings.MANAGE_UNKNOWN_APP_SOURCES",
            &package_uri,
        );
        info!("Android install-unknown-apps permission required; opened app settings");
        return Ok(AndroidInstallOutcome::PermissionRequired);
    }

    let apk_path_str = env
        .new_string(apk_path.to_string_lossy().as_ref())
        .map_err(|e| format!("JNI new_string failed: {e}"))?;
    let apk_file = env
        .new_object(
            "java/io/File",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&apk_path_str)],
        )
        .map_err(|e| format!("Failed to construct java.io.File: {e}"))?;

    let authority_str = env
        .new_string(FILE_PROVIDER_AUTHORITY)
        .map_err(|e| format!("JNI authority string failed: {e}"))?;
    let content_uri = match env.call_static_method(
        "androidx/core/content/FileProvider",
        "getUriForFile",
        "(Landroid/content/Context;Ljava/lang/String;Ljava/io/File;)Landroid/net/Uri;",
        &[
            JValue::Object(&activity),
            JValue::Object(&authority_str),
            JValue::Object(&apk_file),
        ],
    ) {
        Ok(val) => val
            .l()
            .map_err(|e| format!("Invalid FileProvider URI: {e}"))?,
        Err(err) => {
            let _ = env.exception_clear();
            warn!(error = %err, "FileProvider unavailable; falling back to external APK URL");
            return Ok(AndroidInstallOutcome::ManualRequired);
        }
    };

    let action_view = env
        .new_string("android.intent.action.VIEW")
        .map_err(|e| format!("JNI action string failed: {e}"))?;
    let intent = env
        .new_object(
            "android/content/Intent",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&action_view)],
        )
        .map_err(|e| format!("Failed to construct Intent: {e}"))?;

    let mime_str = env
        .new_string(APK_MIME_TYPE)
        .map_err(|e| format!("JNI MIME string failed: {e}"))?;
    env.call_method(
        &intent,
        "setDataAndType",
        "(Landroid/net/Uri;Ljava/lang/String;)Landroid/content/Intent;",
        &[JValue::Object(&content_uri), JValue::Object(&mime_str)],
    )
    .map_err(|e| format!("Intent.setDataAndType failed: {e}"))?;

    let flags = FLAG_GRANT_READ_URI_PERMISSION | FLAG_ACTIVITY_NEW_TASK;
    env.call_method(
        &intent,
        "addFlags",
        "(I)Landroid/content/Intent;",
        &[JValue::Int(flags)],
    )
    .map_err(|e| format!("Intent.addFlags failed: {e}"))?;

    env.call_method(
        &activity,
        "startActivity",
        "(Landroid/content/Intent;)V",
        &[JValue::Object(&intent)],
    )
    .map_err(|e| format!("Context.startActivity failed: {e}"))?;

    info!(apk = ?apk_path, "Launched Android in-place APK installer Intent");
    Ok(AndroidInstallOutcome::Launched)
}

/// Streams signed APK into `<cache_dir>/updates/familion-update.apk` with live progress,
/// verifies SHA-256, and triggers Android's package installer via `MainActivity` / `FileProvider`.
pub async fn download_and_install_apk(
    download_url: &str,
    expected_sha256: &str,
    on_progress: &(dyn Fn(f32) + Send + Sync),
    on_verifying: &(dyn Fn() + Send + Sync),
    on_installing: &(dyn Fn() + Send + Sync),
) -> Result<AndroidInstallOutcome, String> {
    let update_dir = resolve_android_update_dir()?;
    let apk_path = update_dir.join("familion-update.apk");

    if apk_path.is_file()
        && !expected_sha256.trim().is_empty()
        && super::verify_sha256_file(&apk_path, expected_sha256).is_ok()
    {
        info!(dest = ?apk_path, "Reusing already-verified cached Android APK update");
        on_progress(1.0);
        on_installing();
        return launch_android_package_installer(&apk_path);
    }

    info!(url = download_url, dest = ?apk_path, "Downloading Android APK update");
    stream_download_to_file(download_url, &apk_path, expected_sha256, on_progress).await?;

    on_verifying();
    super::verify_sha256_file(&apk_path, expected_sha256)?;

    on_installing();
    launch_android_package_installer(&apk_path)
}
