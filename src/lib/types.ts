export type FileEntry = {
  path: string
  relative_path: string
  title: string
  tags: string[]
  modified_ms: number
}

export type Collection = {
  root: string
  files: FileEntry[]
  last_scanned_ms: number
}

export type PersistedState = {
  collections: Collection[]
  bookmarks: string[]
  bookmark_folders: BookmarkFolder[]
  recents: string[]
  label_rules: LabelRule[]
  app_settings: AppSettings
}

export type LabelRule = {
  label: string
  keywords: string[]
}

export type BookmarkFolder = {
  name: string
  paths: string[]
}

export type AppSettings = {
  refresh_interval_minutes: number
}

export type FileReadResponse = {
  path: string
  title: string
  content: string
  tags: string[]
  modified_ms: number
}

export type SearchResult = {
  path: string
  title: string
  relative_path: string
  root: string
  matched_tags: string[]
  snippet: string
}

export type PluginSettings = {
  math: boolean
  tables: boolean
  mermaid: boolean
  toc: boolean
  code: boolean
  autoRefresh: boolean
}
