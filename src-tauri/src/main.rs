use base64::Engine;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use walkdir::WalkDir;

const MAX_RECENTS: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FileEntry {
    path: String,
    relative_path: String,
    title: String,
    tags: Vec<String>,
    modified_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Collection {
    root: String,
    files: Vec<FileEntry>,
    last_scanned_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LabelRule {
    label: String,
    keywords: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BookmarkFolder {
    name: String,
    paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppSettings {
    refresh_interval_minutes: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            refresh_interval_minutes: 5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct PersistedState {
    collections: Vec<Collection>,
    bookmarks: Vec<String>,
    bookmark_folders: Vec<BookmarkFolder>,
    recents: Vec<String>,
    label_rules: Vec<LabelRule>,
    app_settings: AppSettings,
}

#[derive(Debug, Clone, Serialize)]
struct FileReadResponse {
    path: String,
    title: String,
    content: String,
    tags: Vec<String>,
    modified_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
struct SearchResult {
    path: String,
    title: String,
    relative_path: String,
    root: String,
    matched_tags: Vec<String>,
    snippet: String,
}

struct AppState {
    store: Mutex<PersistedState>,
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn home_dir() -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home);
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn state_file_path() -> PathBuf {
    let mut dir = home_dir();
    dir.push(".markd-rs");
    let _ = fs::create_dir_all(&dir);
    dir.push("state.json");
    dir
}

fn load_state() -> PersistedState {
    let path = state_file_path();
    if !path.exists() {
        return PersistedState {
            label_rules: default_label_rules(),
            ..PersistedState::default()
        };
    }
    let Ok(raw) = fs::read_to_string(path) else {
        return PersistedState {
            label_rules: default_label_rules(),
            ..PersistedState::default()
        };
    };
    let mut state: PersistedState = serde_json::from_str(&raw).unwrap_or_default();
    if state.label_rules.is_empty() {
        state.label_rules = default_label_rules();
    }
    if state.bookmark_folders.is_empty() {
        state.bookmark_folders = vec![BookmarkFolder {
            name: "General".to_string(),
            paths: state.bookmarks.clone(),
        }];
    }
    if state.app_settings.refresh_interval_minutes == 0 {
        state.app_settings = AppSettings::default();
    }
    normalize_bookmark_folders(&mut state);
    state
}

fn save_state(store: &PersistedState) -> Result<(), String> {
    let path = state_file_path();
    let body = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    fs::write(path, body).map_err(|e| e.to_string())
}

fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| {
            let low = e.to_ascii_lowercase();
            low == "md" || low == "markdown" || low == "mdown"
        })
        .unwrap_or(false)
}

fn normalize_path(p: &Path) -> String {
    p.to_string_lossy().to_string()
}

fn default_label_rules() -> Vec<LabelRule> {
    vec![
        LabelRule {
            label: "java".to_string(),
            keywords: vec!["java".into(), "spring".into(), "jvm".into()],
        },
        LabelRule {
            label: "html".to_string(),
            keywords: vec!["html".into(), "dom".into(), "css".into()],
        },
        LabelRule {
            label: "design".to_string(),
            keywords: vec!["design".into(), "ux".into(), "ui".into(), "figma".into()],
        },
        LabelRule {
            label: "rust".to_string(),
            keywords: vec!["rust".into(), "cargo".into(), "borrow checker".into()],
        },
        LabelRule {
            label: "svelte".to_string(),
            keywords: vec!["svelte".into(), "tauri".into(), "vite".into()],
        },
        LabelRule {
            label: "database".to_string(),
            keywords: vec!["sql".into(), "postgres".into(), "mysql".into(), "sqlite".into()],
        },
    ]
}

fn sanitize_label_rules(rules: Vec<LabelRule>) -> Vec<LabelRule> {
    let mut out = Vec::new();
    for rule in rules {
        let label = rule.label.trim().to_ascii_lowercase();
        if label.is_empty() {
            continue;
        }
        let mut keywords = Vec::new();
        for kw in rule.keywords {
            let v = kw.trim().to_ascii_lowercase();
            if !v.is_empty() && !keywords.contains(&v) {
                keywords.push(v);
            }
        }
        if !keywords.is_empty() {
            out.push(LabelRule { label, keywords });
        }
    }
    if out.is_empty() {
        return default_label_rules();
    }
    out
}

fn sanitize_app_settings(mut settings: AppSettings) -> AppSettings {
    settings.refresh_interval_minutes = settings.refresh_interval_minutes.clamp(1, 120);
    settings
}

fn normalize_bookmark_folders(store: &mut PersistedState) {
    if store.bookmark_folders.is_empty() {
        store.bookmark_folders = vec![BookmarkFolder {
            name: "General".to_string(),
            paths: vec![],
        }];
    }
    for folder in &mut store.bookmark_folders {
        folder.name = folder.name.trim().to_string();
        folder.paths.sort();
        folder.paths.dedup();
    }
    store.bookmark_folders.retain(|f| !f.name.is_empty());
    if store.bookmark_folders.is_empty() {
        store.bookmark_folders.push(BookmarkFolder {
            name: "General".to_string(),
            paths: vec![],
        });
    }

    let mut all_paths: Vec<String> = Vec::new();
    for folder in &store.bookmark_folders {
        for p in &folder.paths {
            if !all_paths.contains(p) {
                all_paths.push(p.clone());
            }
        }
    }
    for path in &store.bookmarks {
        if !all_paths.contains(path) {
            all_paths.push(path.clone());
        }
    }
    all_paths.sort();
    all_paths.dedup();
    store.bookmarks = all_paths;
}

fn detect_tags(path: &str, content: &str, rules: &[LabelRule]) -> Vec<String> {
    let mut tags = Vec::new();
    let hay = format!("{}\n{}", path.to_ascii_lowercase(), content.to_ascii_lowercase());
    for rule in rules {
        if rule.keywords.iter().any(|k| hay.contains(k)) {
            tags.push(rule.label.clone());
        }
    }
    tags.sort();
    tags
}

fn file_modified_ms(path: &Path) -> u64 {
    path.metadata()
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn build_file_entry(root: &Path, file: &Path, rules: &[LabelRule]) -> Option<FileEntry> {
    let content = fs::read_to_string(file).ok()?;
    let rel = file.strip_prefix(root).ok()?;
    let title = content
        .lines()
        .find(|line| line.trim_start().starts_with('#'))
        .map(|line| line.trim_start_matches('#').trim().to_string())
        .filter(|line| !line.is_empty())
        .unwrap_or_else(|| {
            file.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("untitled")
                .to_string()
        });

    Some(FileEntry {
        path: normalize_path(file),
        relative_path: normalize_path(rel),
        title,
        tags: detect_tags(&normalize_path(file), &content, rules),
        modified_ms: file_modified_ms(file),
    })
}

fn scan_collection_inner(root: &str, rules: &[LabelRule]) -> Result<Collection, String> {
    let root_path = PathBuf::from(root);
    if !root_path.exists() || !root_path.is_dir() {
        return Err("collection path does not exist or is not a directory".to_string());
    }

    let mut files = Vec::new();
    for entry in WalkDir::new(&root_path).follow_links(true) {
        let entry = match entry {
            Ok(v) => v,
            Err(_) => continue,
        };

        let p = entry.path();
        if p.is_file() && is_markdown(p) {
            if let Some(file_entry) = build_file_entry(&root_path, p, rules) {
                files.push(file_entry);
            }
        }
    }

    files.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    Ok(Collection {
        root: normalize_path(&root_path),
        files,
        last_scanned_ms: now_ms(),
    })
}

fn add_recent_file(store: &mut PersistedState, path: &str) {
    store.recents.retain(|p| p != path);
    store.recents.insert(0, path.to_string());
    if store.recents.len() > MAX_RECENTS {
        store.recents.truncate(MAX_RECENTS);
    }
}

#[tauri::command]
fn create_collection(root: String, state: tauri::State<AppState>) -> Result<Collection, String> {
    let rules = {
        let store = state.store.lock().map_err(|_| "failed to lock state")?;
        if store.label_rules.is_empty() {
            default_label_rules()
        } else {
            store.label_rules.clone()
        }
    };

    let collection = scan_collection_inner(&root, &rules)?;
    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    store.collections.retain(|c| c.root != collection.root);
    store.collections.push(collection.clone());
    save_state(&store)?;
    Ok(collection)
}

#[tauri::command]
fn rescan_collection(root: String, state: tauri::State<AppState>) -> Result<Collection, String> {
    create_collection(root, state)
}

#[tauri::command]
fn remove_collection(root: String, state: tauri::State<AppState>) -> Result<Vec<Collection>, String> {
    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    let prefix = format!("{}/", root);
    store.collections.retain(|c| c.root != root);
    store.bookmarks.retain(|p| !(p == &root || p.starts_with(&prefix)));
    store.recents.retain(|p| !(p == &root || p.starts_with(&prefix)));
    save_state(&store)?;
    Ok(store.collections.clone())
}

#[tauri::command]
fn get_state(state: tauri::State<AppState>) -> Result<PersistedState, String> {
    let store = state.store.lock().map_err(|_| "failed to lock state")?;
    Ok(store.clone())
}

#[tauri::command]
fn read_markdown(path: String, state: tauri::State<AppState>) -> Result<FileReadResponse, String> {
    let path_buf = PathBuf::from(&path);
    if !path_buf.exists() {
        return Err("file not found".to_string());
    }
    let content = fs::read_to_string(&path_buf).map_err(|e| e.to_string())?;
    let title = content
        .lines()
        .find(|line| line.trim_start().starts_with('#'))
        .map(|line| line.trim_start_matches('#').trim().to_string())
        .filter(|line| !line.is_empty())
        .unwrap_or_else(|| {
            path_buf
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("untitled")
                .to_string()
        });
    let rules = {
        let store = state.store.lock().map_err(|_| "failed to lock state")?;
        if store.label_rules.is_empty() {
            default_label_rules()
        } else {
            store.label_rules.clone()
        }
    };
    let tags = detect_tags(&path, &content, &rules);

    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    add_recent_file(&mut store, &path);
    save_state(&store)?;

    Ok(FileReadResponse {
        path,
        title,
        content,
        tags,
        modified_ms: file_modified_ms(&path_buf),
    })
}

#[tauri::command]
fn get_file_modified(path: String) -> Result<u64, String> {
    let p = PathBuf::from(path);
    if !p.exists() {
        return Err("file not found".to_string());
    }
    Ok(file_modified_ms(&p))
}

#[tauri::command]
fn list_all_tags(state: tauri::State<AppState>) -> Result<Vec<String>, String> {
    let store = state.store.lock().map_err(|_| "failed to lock state")?;
    let mut all = Vec::new();
    for collection in &store.collections {
        for file in &collection.files {
            for tag in &file.tags {
                if !all.contains(tag) {
                    all.push(tag.clone());
                }
            }
        }
    }
    all.sort();
    Ok(all)
}

#[tauri::command]
fn search_markdown(
    query: String,
    tag: Option<String>,
    state: tauri::State<AppState>,
) -> Result<Vec<SearchResult>, String> {
    let q = query.to_ascii_lowercase();
    let required_tag = tag.map(|t| t.to_ascii_lowercase());
    let store = state.store.lock().map_err(|_| "failed to lock state")?;

    let mut out = Vec::new();
    for collection in &store.collections {
        for file in &collection.files {
            if let Some(required) = &required_tag {
                if !file.tags.iter().any(|t| t == required) {
                    continue;
                }
            }

            let content = fs::read_to_string(&file.path).unwrap_or_default();
            let hay = format!(
                "{}\n{}\n{}",
                file.title.to_ascii_lowercase(),
                file.relative_path.to_ascii_lowercase(),
                content.to_ascii_lowercase()
            );
            if !q.is_empty() && !hay.contains(&q) {
                continue;
            }

            let snippet = content
                .lines()
                .find(|line| line.to_ascii_lowercase().contains(&q) || q.is_empty())
                .unwrap_or("")
                .trim()
                .chars()
                .take(180)
                .collect::<String>();

            out.push(SearchResult {
                path: file.path.clone(),
                title: file.title.clone(),
                relative_path: file.relative_path.clone(),
                root: collection.root.clone(),
                matched_tags: file.tags.clone(),
                snippet,
            });
        }
    }

    out.sort_by(|a, b| a.title.cmp(&b.title));
    Ok(out)
}

#[tauri::command]
fn list_bookmarks(state: tauri::State<AppState>) -> Result<Vec<String>, String> {
    let store = state.store.lock().map_err(|_| "failed to lock state")?;
    Ok(store.bookmarks.clone())
}

#[tauri::command]
fn add_bookmark(path: String, state: tauri::State<AppState>) -> Result<Vec<String>, String> {
    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    if !store.bookmarks.contains(&path) {
        store.bookmarks.push(path.clone());
    }
    if store.bookmark_folders.is_empty() {
        store.bookmark_folders.push(BookmarkFolder {
            name: "General".to_string(),
            paths: vec![],
        });
    }
    if let Some(default_folder) = store.bookmark_folders.get_mut(0) {
        if !default_folder.paths.contains(&path) {
            default_folder.paths.push(path.clone());
        }
    }
    normalize_bookmark_folders(&mut store);
    store.bookmarks.sort();
    save_state(&store)?;
    Ok(store.bookmarks.clone())
}

#[tauri::command]
fn remove_bookmark(path: String, state: tauri::State<AppState>) -> Result<Vec<String>, String> {
    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    store.bookmarks.retain(|p| p != &path);
    for folder in &mut store.bookmark_folders {
        folder.paths.retain(|p| p != &path);
    }
    normalize_bookmark_folders(&mut store);
    save_state(&store)?;
    Ok(store.bookmarks.clone())
}

#[tauri::command]
fn list_bookmark_folders(state: tauri::State<AppState>) -> Result<Vec<BookmarkFolder>, String> {
    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    normalize_bookmark_folders(&mut store);
    save_state(&store)?;
    Ok(store.bookmark_folders.clone())
}

#[tauri::command]
fn create_bookmark_folder(
    name: String,
    state: tauri::State<AppState>,
) -> Result<Vec<BookmarkFolder>, String> {
    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    let trimmed = name.trim().to_string();
    if trimmed.is_empty() {
        return Err("folder name cannot be empty".to_string());
    }
    if store
        .bookmark_folders
        .iter()
        .any(|f| f.name.eq_ignore_ascii_case(&trimmed))
    {
        return Err("bookmark folder already exists".to_string());
    }
    store.bookmark_folders.push(BookmarkFolder {
        name: trimmed,
        paths: vec![],
    });
    normalize_bookmark_folders(&mut store);
    save_state(&store)?;
    Ok(store.bookmark_folders.clone())
}

#[tauri::command]
fn delete_bookmark_folder(
    name: String,
    state: tauri::State<AppState>,
) -> Result<Vec<BookmarkFolder>, String> {
    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    let trimmed = name.trim().to_string();
    if trimmed.is_empty() {
        return Err("folder name cannot be empty".to_string());
    }
    store.bookmark_folders.retain(|f| f.name != trimmed);
    store.bookmarks = store
        .bookmark_folders
        .iter()
        .flat_map(|f| f.paths.clone())
        .collect::<Vec<_>>();
    normalize_bookmark_folders(&mut store);
    save_state(&store)?;
    Ok(store.bookmark_folders.clone())
}

#[tauri::command]
fn move_bookmark_to_folder(
    path: String,
    folder: String,
    state: tauri::State<AppState>,
) -> Result<Vec<BookmarkFolder>, String> {
    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    let folder_name = folder.trim().to_string();
    if folder_name.is_empty() {
        return Err("folder name cannot be empty".to_string());
    }

    for f in &mut store.bookmark_folders {
        f.paths.retain(|p| p != &path);
    }

    if let Some(target) = store.bookmark_folders.iter_mut().find(|f| f.name == folder_name) {
        if !target.paths.contains(&path) {
            target.paths.push(path.clone());
        }
    } else {
        store.bookmark_folders.push(BookmarkFolder {
            name: folder_name.clone(),
            paths: vec![path.clone()],
        });
    }
    if !store.bookmarks.contains(&path) {
        store.bookmarks.push(path);
    }
    normalize_bookmark_folders(&mut store);
    save_state(&store)?;
    Ok(store.bookmark_folders.clone())
}

#[tauri::command]
fn list_recent(state: tauri::State<AppState>) -> Result<Vec<String>, String> {
    let store = state.store.lock().map_err(|_| "failed to lock state")?;
    Ok(store.recents.clone())
}

#[tauri::command]
fn clear_recent(state: tauri::State<AppState>) -> Result<Vec<String>, String> {
    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    store.recents.clear();
    save_state(&store)?;
    Ok(store.recents.clone())
}

#[tauri::command]
fn remove_recent(path: String, state: tauri::State<AppState>) -> Result<Vec<String>, String> {
    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    store.recents.retain(|p| p != &path);
    save_state(&store)?;
    Ok(store.recents.clone())
}

#[tauri::command]
fn get_label_rules(state: tauri::State<AppState>) -> Result<Vec<LabelRule>, String> {
    let store = state.store.lock().map_err(|_| "failed to lock state")?;
    if store.label_rules.is_empty() {
        return Ok(default_label_rules());
    }
    Ok(store.label_rules.clone())
}

#[tauri::command]
fn update_label_rules(
    rules: Vec<LabelRule>,
    state: tauri::State<AppState>,
) -> Result<Vec<LabelRule>, String> {
    let sanitized = sanitize_label_rules(rules);
    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    store.label_rules = sanitized.clone();
    save_state(&store)?;
    Ok(sanitized)
}

#[tauri::command]
fn get_app_settings(state: tauri::State<AppState>) -> Result<AppSettings, String> {
    let store = state.store.lock().map_err(|_| "failed to lock state")?;
    Ok(sanitize_app_settings(store.app_settings.clone()))
}

#[tauri::command]
fn update_app_settings(
    settings: AppSettings,
    state: tauri::State<AppState>,
) -> Result<AppSettings, String> {
    let sanitized = sanitize_app_settings(settings);
    let mut store = state.store.lock().map_err(|_| "failed to lock state")?;
    store.app_settings = sanitized.clone();
    save_state(&store)?;
    Ok(sanitized)
}

#[tauri::command]
fn copy_png_to_clipboard(png_data_url: String) -> Result<(), String> {
    let base64_part = if let Some((_, b64)) = png_data_url.split_once(',') {
        b64
    } else {
        png_data_url.as_str()
    };

    let png_bytes = base64::engine::general_purpose::STANDARD
        .decode(base64_part.trim())
        .map_err(|e| format!("failed to decode base64 png: {e}"))?;

    let image = image::load_from_memory_with_format(&png_bytes, image::ImageFormat::Png)
        .map_err(|e| format!("failed to decode png image: {e}"))?
        .to_rgba8();
    let (width, height) = image.dimensions();

    let mut clipboard =
        arboard::Clipboard::new().map_err(|e| format!("failed to open clipboard: {e}"))?;
    clipboard
        .set_image(arboard::ImageData {
            width: width as usize,
            height: height as usize,
            bytes: Cow::Owned(image.into_raw()),
        })
        .map_err(|e| format!("failed to set image to clipboard: {e}"))?;

    Ok(())
}

fn main() {
    let state = AppState {
        store: Mutex::new(load_state()),
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            create_collection,
            rescan_collection,
            remove_collection,
            get_state,
            read_markdown,
            get_file_modified,
            list_all_tags,
            search_markdown,
            list_bookmarks,
            add_bookmark,
            remove_bookmark,
            list_bookmark_folders,
            create_bookmark_folder,
            delete_bookmark_folder,
            move_bookmark_to_folder,
            list_recent,
            clear_recent,
            remove_recent,
            get_label_rules,
            update_label_rules,
            get_app_settings,
            update_app_settings,
            copy_png_to_clipboard,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run tauri app");
}
