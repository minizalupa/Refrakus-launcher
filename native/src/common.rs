pub const APP_NAME: &str = "Refrakus Launcher";
pub const APP_VERSION: &str = "1.0.25";
pub const DEFAULT_GITHUB_REPO: &str = "minizalupa/Refrakus-launcher";
pub const RUNTIME_ASSET_DXR10: &str = "RefrakusRuntime_DXR10.zip";
pub const RUNTIME_ASSET_DXR11: &str = "RefrakusRuntime_DXR11.zip";

pub fn webview_data_dir() -> std::path::PathBuf {
    #[cfg(windows)]
    let base = std::env::var("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    #[cfg(not(windows))]
    let base = std::env::var("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            std::env::var("HOME")
                .map(|h| std::path::PathBuf::from(h).join(".local").join("share"))
                .unwrap_or_else(|_| std::env::temp_dir())
        });
    #[cfg(windows)]
    let dir = base.join("Refrakus-launcher").join("WebView2");
    #[cfg(not(windows))]
    let dir = base.join("Refrakus-launcher").join("webview");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// JS bridge that makes existing `pywebview.api.<method>(...args)` calls work seamlessly over wry IPC.
pub const IPC_BRIDGE_JS: &str = r#"
(function() {
  let _seq = 1;
  const _pending = new Map();

  window.__rustResolve = function(id, ok, value) {
    const p = _pending.get(id);
    if (!p) return;
    _pending.delete(id);
    if (ok) p.resolve(value);
    else p.reject(new Error(String(value)));
  };

  const api = new Proxy({}, {
    get(_target, prop) {
      return function(...args) {
        return new Promise((resolve, reject) => {
          const id = _seq++;
          _pending.set(id, { resolve, reject });
          window.ipc.postMessage(JSON.stringify({ id, method: String(prop), args }));
        });
      };
    }
  });

  window.pywebview = { api };
  window.__pywebviewReady = true;

  // Support dragging frameless window via .pywebview-drag-region
  window.addEventListener('DOMContentLoaded', () => {
    document.addEventListener('mousedown', (e) => {
      if (e.button === 0 && e.target && e.target.closest && e.target.closest('.pywebview-drag-region')) {
        window.ipc.postMessage(JSON.stringify({ id: 0, method: '__drag_window', args: [] }));
      }
    });
    setTimeout(() => window.dispatchEvent(new Event('pywebviewready')), 0);
  });
})();
"#;
