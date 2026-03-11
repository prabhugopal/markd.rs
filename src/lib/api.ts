import { invoke } from '@tauri-apps/api/tauri'
import type { AppSettings, BookmarkFolder, Collection, FileReadResponse, LabelRule, PersistedState, SearchResult } from './types'

export const api = {
  getState: () => invoke<PersistedState>('get_state'),
  createCollection: (root: string) => invoke<Collection>('create_collection', { root }),
  rescanCollection: (root: string) => invoke<Collection>('rescan_collection', { root }),
  removeCollection: (root: string) => invoke<Collection[]>('remove_collection', { root }),
  readMarkdown: (path: string) => invoke<FileReadResponse>('read_markdown', { path }),
  getFileModified: (path: string) => invoke<number>('get_file_modified', { path }),
  searchMarkdown: (query: string, tag?: string) => invoke<SearchResult[]>('search_markdown', { query, tag }),
  listTags: () => invoke<string[]>('list_all_tags'),
  listBookmarks: () => invoke<string[]>('list_bookmarks'),
  addBookmark: (path: string) => invoke<string[]>('add_bookmark', { path }),
  removeBookmark: (path: string) => invoke<string[]>('remove_bookmark', { path }),
  listBookmarkFolders: () => invoke<BookmarkFolder[]>('list_bookmark_folders'),
  createBookmarkFolder: (name: string) => invoke<BookmarkFolder[]>('create_bookmark_folder', { name }),
  deleteBookmarkFolder: (name: string) => invoke<BookmarkFolder[]>('delete_bookmark_folder', { name }),
  moveBookmarkToFolder: (path: string, folder: string) =>
    invoke<BookmarkFolder[]>('move_bookmark_to_folder', { path, folder }),
  listRecent: () => invoke<string[]>('list_recent'),
  clearRecent: () => invoke<string[]>('clear_recent'),
  removeRecent: (path: string) => invoke<string[]>('remove_recent', { path }),
  getLabelRules: () => invoke<LabelRule[]>('get_label_rules'),
  updateLabelRules: (rules: LabelRule[]) => invoke<LabelRule[]>('update_label_rules', { rules }),
  getAppSettings: () => invoke<AppSettings>('get_app_settings'),
  updateAppSettings: (settings: AppSettings) => invoke<AppSettings>('update_app_settings', { settings }),
  copyPngToClipboard: (pngDataUrl: string) => invoke<void>('copy_png_to_clipboard', { pngDataUrl }),
}
