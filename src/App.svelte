<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { open, save } from '@tauri-apps/api/dialog'
  import { writeText as tauriWriteClipboardText } from '@tauri-apps/api/clipboard'
  import { writeBinaryFile, writeTextFile } from '@tauri-apps/api/fs'
  import mermaid from 'mermaid'
  import {
    Bolt,
    BookMarked,
    Bookmark,
    ChevronDown,
    ChevronRight,
    FileSearch,
    FileText,
    FolderPlus,
    History,
    Home,
    Library,
    ListTree,
    Moon,
    PanelLeftClose,
    PanelLeftOpen,
    Plus,
    RefreshCcw,
    Save,
    Search,
    Settings2,
    Sigma,
    Sparkles,
    Star,
    Sun,
    Table2,
    Trash2,
    Workflow,
    Code2,
    Copy,
  } from 'lucide-svelte'
  import { api } from './lib/api'
  import CollectionTree from './lib/CollectionTree.svelte'
  import FileTree from './lib/FileTree.svelte'
  import { buildCollectionTree } from './lib/collection-tree'
  import { buildFileTree } from './lib/tree'
  import { loadPluginSettings, renderMarkdown, savePluginSettings } from './lib/markdown'
  import type { AppSettings, BookmarkFolder, Collection, FileReadResponse, LabelRule, PluginSettings, SearchResult } from './lib/types'

  type TocItem = { id: string; title: string; level: number }
  type MermaidDiagram = { id: string; code: string; svg: string; zoom: number }

  let collections: Collection[] = []
  let bookmarks: string[] = []
  let bookmarkFolders: BookmarkFolder[] = []
  let recents: string[] = []
  let allTags: string[] = []

  let selectedCollectionRoot = ''
  let selectedFilePath = ''
  let currentFile: FileReadResponse | null = null
  let renderedHtml = ''
  let toc: TocItem[] = []
  let tocCollapsed = false

  let searchText = ''
  let searchResults: SearchResult[] = []
  let activeTag = ''
  let loading = false
  let error = ''

  let collectionFileSearch = ''
  let sidebarCollapsed = false
  let showExtensions = false
  let showSettings = false
  let collectionsCollapsed = false
  let recentCollapsed = false
  let bookmarksCollapsed = false
  let filePanelCollapsed = false
  let showHomeView = true

  let pluginSettings: PluginSettings = loadPluginSettings()
  let lastModifiedMs = 0
  let mermaidDiagrams: MermaidDiagram[] = []
  let isDarkMode = false
  let toastMessage = ''
  let toastTone: 'info' | 'success' | 'error' = 'info'
  let toastTimer: ReturnType<typeof setTimeout> | null = null
  let refreshingCollections = new Set<string>()
  let labelRules: LabelRule[] = []
  let refreshIntervalMinutes = 5
  let savingSettings = false
  let newBookmarkFolderName = ''
  let confirmOpen = false
  let confirmTitle = 'Confirm'
  let confirmMessage = ''
  let confirmButton = 'Confirm'
  let confirmResolver: ((ok: boolean) => void) | null = null

  const editorContainerId = 'markdown-viewer'

  const tagPalette = [
    'bg-rose-100 text-rose-700 dark:bg-rose-900/40 dark:text-rose-300',
    'bg-orange-100 text-orange-700 dark:bg-orange-900/40 dark:text-orange-300',
    'bg-amber-100 text-amber-700 dark:bg-amber-900/40 dark:text-amber-300',
    'bg-lime-100 text-lime-700 dark:bg-lime-900/40 dark:text-lime-300',
    'bg-emerald-100 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-300',
    'bg-sky-100 text-sky-700 dark:bg-sky-900/40 dark:text-sky-300',
    'bg-indigo-100 text-indigo-700 dark:bg-indigo-900/40 dark:text-indigo-300',
    'bg-fuchsia-100 text-fuchsia-700 dark:bg-fuchsia-900/40 dark:text-fuchsia-300',
  ]

  $: selectedCollection = collections.find((c) => c.root === selectedCollectionRoot) ?? null
  $: collectionTreeNodes = buildCollectionTree(collections)
  $: fileTreeNodes = selectedCollection ? buildFileTree(selectedCollection.files, collectionFileSearch, activeTag) : []
  $: selectedCollectionTags = selectedCollection ? Array.from(new Set(selectedCollection.files.flatMap((f) => f.tags))).sort() : []
  $: wordCount = currentFile ? currentFile.content.split(/\s+/).filter(Boolean).length : 0
  $: fileDisplayMap = buildFileDisplayMap(collections)
  $: fileTagsMap = buildFileTagsMap(collections)

  function basename(path: string): string {
    const parts = path.split('/').filter(Boolean)
    return parts[parts.length - 1] ?? path
  }

  function tagColorClass(tag: string): string {
    let hash = 0
    for (let i = 0; i < tag.length; i++) hash = (hash * 31 + tag.charCodeAt(i)) >>> 0
    return tagPalette[hash % tagPalette.length]
  }

  function buildFileDisplayMap(allCollections: Collection[]): Map<string, string> {
    const map = new Map<string, string>()
    for (const collection of allCollections) {
      for (const file of collection.files) {
        map.set(file.path, file.title || basename(file.path))
      }
    }
    return map
  }

  function buildFileTagsMap(allCollections: Collection[]): Map<string, string[]> {
    const map = new Map<string, string[]>()
    for (const collection of allCollections) {
      for (const file of collection.files) {
        map.set(file.path, file.tags || [])
      }
    }
    return map
  }

  function fileLabel(path: string): string {
    return fileDisplayMap.get(path) ?? basename(path)
  }

  function fileTags(path: string): string[] {
    return fileTagsMap.get(path) ?? []
  }

  function pushRecentLocal(path: string) {
    const next = recents.filter((p) => p !== path)
    next.unshift(path)
    recents = next.slice(0, 50)
  }

  function applyTheme(nextDark: boolean) {
    isDarkMode = nextDark
    document.documentElement.classList.toggle('dark', nextDark)
    localStorage.setItem('markd-theme', nextDark ? 'dark' : 'light')
    if (currentFile) void updateRenderedContent(currentFile.content)
  }

  function goHome() {
    selectedFilePath = ''
    currentFile = null
    renderedHtml = ''
    toc = []
    searchResults = []
    searchText = ''
    showHomeView = true
  }

  function toggleExtensionsPanel() {
    if (sidebarCollapsed) {
      sidebarCollapsed = false
      showExtensions = true
      return
    }
    showExtensions = !showExtensions
  }

  function toggleSettingsPanel() {
    if (sidebarCollapsed) {
      sidebarCollapsed = false
      showSettings = true
      return
    }
    showSettings = !showSettings
  }

  function openCollectionsHome() {
    if (sidebarCollapsed) sidebarCollapsed = false
    showHomeView = true
    recentCollapsed = false
    collectionsCollapsed = false
  }

  function showToast(message: string, tone: 'info' | 'success' | 'error' = 'info') {
    toastMessage = message
    toastTone = tone
    if (toastTimer) clearTimeout(toastTimer)
    toastTimer = setTimeout(() => {
      toastMessage = ''
      toastTimer = null
    }, 2200)
  }

  function askConfirm(title: string, message: string, button = 'Confirm'): Promise<boolean> {
    confirmTitle = title
    confirmMessage = message
    confirmButton = button
    confirmOpen = true
    return new Promise<boolean>((resolve) => {
      confirmResolver = resolve
    })
  }

  function resolveConfirm(ok: boolean) {
    confirmOpen = false
    if (confirmResolver) confirmResolver(ok)
    confirmResolver = null
  }

  function safeFileStem(raw: string): string {
    return raw.replace(/[^a-zA-Z0-9-_]+/g, '-').replace(/-+/g, '-').replace(/^-|-$/g, '') || 'diagram'
  }

  async function askSavePath(defaultName: string, filters: Array<{ name: string; extensions: string[] }>) {
    const selected = await save({
      defaultPath: defaultName,
      filters,
    })
    if (!selected || typeof selected !== 'string') return null
    return selected
  }

  async function copyText(value: string): Promise<void> {
    try {
      await navigator.clipboard.writeText(value)
      return
    } catch {
      // fallback below
    }
    await tauriWriteClipboardText(value)
  }

  async function withTimeout<T>(promise: Promise<T>, ms: number): Promise<T> {
    let timer: ReturnType<typeof setTimeout> | null = null
    try {
      return await Promise.race([
        promise,
        new Promise<T>((_, reject) => {
          timer = setTimeout(() => reject(new Error('operation timed out')), ms)
        }),
      ])
    } finally {
      if (timer) clearTimeout(timer)
    }
  }

  async function initialize() {
    loading = true
    error = ''
    try {
      const savedTheme = localStorage.getItem('markd-theme')
      applyTheme(savedTheme ? savedTheme === 'dark' : window.matchMedia('(prefers-color-scheme: dark)').matches)

      const state = await api.getState()
      collections = state.collections
      bookmarks = state.bookmarks
      bookmarkFolders = state.bookmark_folders?.length ? state.bookmark_folders : await api.listBookmarkFolders()
      recents = state.recents
      labelRules = state.label_rules?.length ? state.label_rules : await api.getLabelRules()
      const appSettings: AppSettings = state.app_settings ?? (await api.getAppSettings())
      refreshIntervalMinutes = Math.min(120, Math.max(1, appSettings.refresh_interval_minutes || 5))
      allTags = await api.listTags()
      if (collections.length > 0) selectedCollectionRoot = collections[0].root
    } catch (e) {
      error = String(e)
    } finally {
      loading = false
    }
  }

  async function chooseCollection() {
    try {
      const selected = await open({ directory: true, multiple: false, title: 'Select markdown collection folder' })
      if (!selected || typeof selected !== 'string') return

      const collection = await api.createCollection(selected)
      collections = [...collections.filter((c) => c.root !== collection.root), collection]
      selectedCollectionRoot = collection.root
      filePanelCollapsed = false
      collectionFileSearch = ''
      activeTag = ''
      sidebarCollapsed = false
      collectionsCollapsed = false
      searchResults = []
      allTags = await api.listTags()
      showToast(`Collection added: ${basename(collection.root)}`, 'success')
    } catch (e) {
      error = String(e)
    }
  }

  async function chooseSingleFile() {
    try {
      const selected = await open({
        directory: false,
        multiple: false,
        title: 'Open markdown file',
        filters: [{ name: 'Markdown', extensions: ['md', 'markdown', 'mdown'] }],
      })
      if (!selected || typeof selected !== 'string') return
      await openFile(selected)
    } catch (e) {
      error = String(e)
    }
  }

  async function rescanSelectedCollection() {
    if (!selectedCollectionRoot) return
    try {
      const updated = await api.rescanCollection(selectedCollectionRoot)
      collections = collections.map((c) => (c.root === updated.root ? updated : c))
      activeTag = ''
      allTags = await api.listTags()
    } catch (e) {
      error = String(e)
    }
  }

  async function activateCollection(root: string) {
    selectedCollectionRoot = root
    collectionFileSearch = ''
    activeTag = ''
    filePanelCollapsed = false
    void maybeRefreshCollection(root)
  }

  async function removeCollection(root: string) {
    if (!root) return
    const name = basename(root)
    const ok = await askConfirm('Remove Collection', `Remove collection "${name}"?`, 'Remove')
    if (!ok) return
    try {
      const nextCollections = await api.removeCollection(root)
      collections = nextCollections
      if (selectedCollectionRoot === root) {
        selectedCollectionRoot = nextCollections[0]?.root ?? ''
        if (!selectedCollectionRoot) {
          filePanelCollapsed = true
        }
      }
      allTags = await api.listTags()
      showToast(`Collection removed: ${name}`, 'success')
    } catch (e) {
      error = String(e)
    }
  }

  async function maybeRefreshCollection(root: string) {
    if (!root || refreshingCollections.has(root)) return
    const existing = collections.find((c) => c.root === root)
    if (!existing) return

    const age = Date.now() - existing.last_scanned_ms
    const autoRescanIntervalMs = Math.min(120, Math.max(1, refreshIntervalMinutes)) * 60 * 1000
    if (age < autoRescanIntervalMs) return

    refreshingCollections = new Set([...refreshingCollections, root])
    try {
      const updated = await api.rescanCollection(root)
      collections = collections.map((c) => (c.root === updated.root ? updated : c))
      allTags = await api.listTags()
      showToast('Collection refreshed from disk', 'info')
    } catch {
      // keep cached collection when background refresh fails
    } finally {
      const next = new Set(refreshingCollections)
      next.delete(root)
      refreshingCollections = next
    }
  }

  async function openFile(path: string) {
    if (!path) return
    selectedFilePath = path
    pushRecentLocal(path)
    recentCollapsed = false
    filePanelCollapsed = true
    showHomeView = false
    try {
      const file = await api.readMarkdown(path)
      currentFile = file
      lastModifiedMs = file.modified_ms
      await updateRenderedContent(file.content)
      const syncedRecents = await api.listRecent()
      if (syncedRecents.length > 0) {
        recents = syncedRecents
      }
    } catch (e) {
      error = String(e)
    }
  }

  async function manualRefresh() {
    if (selectedFilePath) await openFile(selectedFilePath)
  }

  async function runSearch() {
    try {
      const q = searchText.trim()
      if (!q) {
        searchResults = []
        return
      }
      collectionsCollapsed = true
      recentCollapsed = true
      bookmarksCollapsed = true
      searchResults = await api.searchMarkdown(q, activeTag || undefined)
    } catch (e) {
      error = String(e)
    }
  }

  async function toggleBookmark(path: string) {
    if (!path) return
    try {
      if (bookmarks.includes(path)) {
        const ok = await askConfirm('Remove Bookmark', `Remove bookmark "${fileLabel(path)}"?`, 'Remove')
        if (!ok) return
        bookmarks = await api.removeBookmark(path)
      } else {
        bookmarks = await api.addBookmark(path)
      }
      bookmarkFolders = await api.listBookmarkFolders()
    } catch (e) {
      error = String(e)
    }
  }

  async function clearRecent() {
    const ok = await askConfirm('Clear Recents', 'Clear all recent files?', 'Clear')
    if (!ok) return
    try {
      recents = await api.clearRecent()
    } catch (e) {
      error = String(e)
    }
  }

  async function removeRecent(path: string) {
    if (!path) return
    const ok = await askConfirm('Remove Recent', `Remove "${fileLabel(path)}" from recents?`, 'Remove')
    if (!ok) return
    try {
      recents = await api.removeRecent(path)
      showToast('Removed from recents', 'success')
    } catch (e) {
      error = String(e)
    }
  }

  function addLabelRule() {
    labelRules = [...labelRules, { label: '', keywords: [] }]
  }

  function removeLabelRule(index: number) {
    labelRules = labelRules.filter((_, i) => i !== index)
  }

  function setLabelRuleName(index: number, value: string) {
    const next = [...labelRules]
    next[index] = { ...next[index], label: value }
    labelRules = next
  }

  function setLabelRuleKeywords(index: number, value: string) {
    const keywords = value
      .split(',')
      .map((v) => v.trim())
      .filter(Boolean)
    const next = [...labelRules]
    next[index] = { ...next[index], keywords }
    labelRules = next
  }

  function onLabelRuleNameInput(index: number, event: Event) {
    setLabelRuleName(index, (event.currentTarget as HTMLInputElement).value)
  }

  function onLabelRuleKeywordsInput(index: number, event: Event) {
    setLabelRuleKeywords(index, (event.currentTarget as HTMLInputElement).value)
  }

  function labelKeywordsText(rule: LabelRule): string {
    return rule.keywords.join(', ')
  }

  function folderForBookmark(path: string): string {
    return bookmarkFolders.find((f) => f.paths.includes(path))?.name ?? ''
  }

  async function createBookmarkFolder() {
    const name = newBookmarkFolderName.trim()
    if (!name) return
    try {
      bookmarkFolders = await api.createBookmarkFolder(name)
      newBookmarkFolderName = ''
      showToast('Bookmark folder created', 'success')
    } catch (e) {
      error = String(e)
    }
  }

  async function deleteBookmarkFolder(name: string) {
    const ok = await askConfirm('Delete Bookmark Folder', `Delete folder "${name}" and contained bookmarks?`, 'Delete')
    if (!ok) return
    try {
      bookmarkFolders = await api.deleteBookmarkFolder(name)
      bookmarks = bookmarkFolders.flatMap((f) => f.paths)
      showToast(`Folder removed: ${name}`, 'success')
    } catch (e) {
      error = String(e)
    }
  }

  async function moveBookmarkFolder(path: string, folder: string) {
    if (!folder) return
    try {
      bookmarkFolders = await api.moveBookmarkToFolder(path, folder)
      bookmarks = bookmarkFolders.flatMap((f) => f.paths)
    } catch (e) {
      error = String(e)
    }
  }

  function onBookmarkFolderChange(path: string, event: Event) {
    const folder = (event.currentTarget as HTMLSelectElement).value
    void moveBookmarkFolder(path, folder)
  }

  async function saveAppSettings() {
    savingSettings = true
    try {
      labelRules = await api.updateLabelRules(labelRules)
      const saved = await api.updateAppSettings({
        refresh_interval_minutes: Math.min(120, Math.max(1, Math.round(refreshIntervalMinutes))),
      })
      refreshIntervalMinutes = saved.refresh_interval_minutes
      showToast('Settings saved', 'success')
      allTags = await api.listTags()
    } catch (e) {
      error = String(e)
    } finally {
      savingSettings = false
    }
  }

  function togglePlugin(name: keyof PluginSettings) {
    pluginSettings = { ...pluginSettings, [name]: !pluginSettings[name] }
    savePluginSettings(pluginSettings)
    if (currentFile) void updateRenderedContent(currentFile.content)
  }

  function headingId(label: string, index: number): string {
    return `${label.toLowerCase().replace(/[^a-z0-9]+/g, '-')}-${index}`
  }

  async function updateRenderedContent(source: string) {
    renderedHtml = renderMarkdown(source, pluginSettings)
    await tick()

    const root = document.getElementById(editorContainerId)
    if (!root) return

    const headings = Array.from(root.querySelectorAll('h1, h2, h3'))
    toc = headings.map((node, index) => {
      const title = (node.textContent || '').trim()
      const id = headingId(title || `section-${index}`, index)
      node.id = id
      return { id, title: title || `Section ${index + 1}`, level: Number(node.tagName.slice(1)) }
    })

    await renderMermaid(root)
  }

  async function renderMermaid(root: HTMLElement) {
    mermaidDiagrams = []
    if (!pluginSettings.mermaid) return

    mermaid.initialize({ startOnLoad: false, theme: isDarkMode ? 'dark' : 'default', securityLevel: 'loose' })

    const blocks = Array.from(root.querySelectorAll('pre > code.language-mermaid'))
    for (let i = 0; i < blocks.length; i++) {
      const codeNode = blocks[i]
      const code = codeNode.textContent || ''
      const blockId = `mermaid-${Date.now()}-${i}`

      try {
        const rendered = await mermaid.render(blockId, code)
        const wrapper = document.createElement('div')
        wrapper.className = 'mermaid-block rounded-xl border border-slate-200 bg-white p-3 dark:border-slate-700 dark:bg-slate-900'
        wrapper.setAttribute('data-mermaid-id', blockId)

        const toolbar = document.createElement('div')
        toolbar.className = 'mermaid-toolbar mb-2 flex flex-wrap items-center gap-2'

        const addToolBtn = (label: string, text: string, onClick: () => void) => {
          const btn = document.createElement('button')
          btn.className = 'mermaid-tool-btn'
          btn.textContent = text
          btn.title = label
          btn.addEventListener('click', onClick)
          toolbar.appendChild(btn)
        }

        addToolBtn('Zoom In', '+', () => zoomMermaid(blockId, 0.1))
        addToolBtn('Zoom Out', '-', () => zoomMermaid(blockId, -0.1))
        addToolBtn('Copy Mermaid Code', '</>', () => void copyMermaidCode(code))
        addToolBtn('Copy SVG', 'SVG', () => void copyMermaidSvg(rendered.svg))
        addToolBtn('Download SVG', '⬇ SVG', () => downloadMermaidSvg(blockId, rendered.svg))
        addToolBtn('Copy PNG', 'PNG', () => void copyMermaidPngWithStatus(rendered.svg))
        addToolBtn('Download PNG', '⬇ PNG', () => {
          void downloadMermaidPng(blockId, rendered.svg)
            .then(() => showToast('PNG downloaded', 'success'))
            .catch(() => showToast('Could not download PNG', 'error'))
        })

        const diagram = document.createElement('div')
        diagram.className = 'mermaid-diagram'
        diagram.innerHTML = rendered.svg

        wrapper.appendChild(toolbar)
        wrapper.appendChild(diagram)
        codeNode.parentElement?.replaceWith(wrapper)
        mermaidDiagrams = [...mermaidDiagrams, { id: blockId, code, svg: rendered.svg, zoom: 1 }]
      } catch {
        continue
      }
    }
  }

  function zoomMermaid(id: string, delta: number) {
    mermaidDiagrams = mermaidDiagrams.map((d) => {
      if (d.id !== id) return d
      const next = Math.min(2.5, Math.max(0.5, d.zoom + delta))
      const node = document.querySelector(`[data-mermaid-id='${id}'] svg`) as SVGElement | null
      if (node) {
        node.style.transform = `scale(${next})`
        node.style.transformOrigin = 'top left'
      }
      return { ...d, zoom: next }
    })
  }

  async function copyMermaidCode(code: string) {
    try {
      await copyText(code)
      showToast('Mermaid code copied', 'success')
    } catch {
      showToast('Could not copy mermaid code', 'error')
    }
  }

  async function copyMermaidSvg(svg: string) {
    try {
      await copyText(svg)
      showToast('SVG source copied as text', 'success')
    } catch {
      showToast('Could not copy SVG', 'error')
    }
  }

  async function downloadMermaidSvg(id: string, svg: string) {
    const path = await askSavePath(`${safeFileStem(id)}.svg`, [{ name: 'SVG', extensions: ['svg'] }])
    if (!path) {
      showToast('Save cancelled', 'info')
      return
    }
    await writeTextFile(path, svg)
    showToast(`SVG saved: ${path}`, 'success')
  }

  async function copyMermaidPng(svg: string) {
    const blob = new Blob([svg], { type: 'image/svg+xml' })
    const url = URL.createObjectURL(blob)
    const img = new Image()
    img.crossOrigin = 'anonymous'
    img.src = url

    await new Promise<void>((resolve, reject) => {
      img.onload = () => {
        const canvas = document.createElement('canvas')
        canvas.width = img.width
        canvas.height = img.height
        const ctx = canvas.getContext('2d')
        if (!ctx) {
          reject(new Error('canvas context unavailable'))
          return
        }
        ctx.drawImage(img, 0, 0)
        try {
          canvas.toBlob(async (pngBlob) => {
            try {
              if (!pngBlob || !('ClipboardItem' in window) || !navigator.clipboard?.write) {
                throw new Error('clipboard image write unsupported')
              }
              await navigator.clipboard.write([new ClipboardItem({ 'image/png': pngBlob })])
              URL.revokeObjectURL(url)
              resolve()
            } catch (err) {
              try {
                const dataUrl = await renderSvgToPngDataUrl(svg)
                await api.copyPngToClipboard(dataUrl)
                URL.revokeObjectURL(url)
                resolve()
              } catch {
                URL.revokeObjectURL(url)
                reject(err)
              }
            }
          }, 'image/png')
        } catch (err) {
          URL.revokeObjectURL(url)
          reject(err)
        }
      }
      img.onerror = () => reject(new Error('failed to convert svg'))
    })
  }

  async function copyMermaidPngWithStatus(svg: string) {
    showToast('Copying PNG...', 'info')
    try {
      await withTimeout(copyMermaidPng(svg), 3500)
      showToast('PNG copied to clipboard', 'success')
      return
    } catch {
      // fallback below
    }

    try {
      const dataUrl = await withTimeout(renderSvgToPngDataUrl(svg), 2500)
      await withTimeout(copyText(dataUrl), 1500)
      showToast('PNG image-copy blocked. Copied PNG data URL text.', 'info')
    } catch {
      showToast('PNG copy failed. Use Download PNG.', 'error')
    }
  }

  async function renderSvgToPngDataUrl(svg: string): Promise<string> {
    const blob = new Blob([svg], { type: 'image/svg+xml' })
    const url = URL.createObjectURL(blob)
    const img = new Image()
    img.crossOrigin = 'anonymous'
    img.src = url
    return await new Promise<string>((resolve, reject) => {
      img.onload = () => {
        const canvas = document.createElement('canvas')
        canvas.width = img.width
        canvas.height = img.height
        const ctx = canvas.getContext('2d')
        if (!ctx) {
          URL.revokeObjectURL(url)
          reject(new Error('canvas context unavailable'))
          return
        }
        ctx.drawImage(img, 0, 0)
        const dataUrl = canvas.toDataURL('image/png')
        URL.revokeObjectURL(url)
        resolve(dataUrl)
      }
      img.onerror = () => reject(new Error('failed to convert svg'))
    })
  }

  async function downloadMermaidPng(id: string, svg: string) {
    const blob = new Blob([svg], { type: 'image/svg+xml' })
    const url = URL.createObjectURL(blob)
    const img = new Image()
    img.crossOrigin = 'anonymous'
    img.src = url

    await new Promise<void>((resolve, reject) => {
      img.onload = () => {
        const canvas = document.createElement('canvas')
        canvas.width = img.width
        canvas.height = img.height
        const ctx = canvas.getContext('2d')
        if (!ctx) {
          reject(new Error('canvas context unavailable'))
          return
        }
        ctx.drawImage(img, 0, 0)
        canvas.toBlob(async (pngBlob) => {
          if (!pngBlob) {
            URL.revokeObjectURL(url)
            reject(new Error('failed to create png blob'))
            return
          }
          try {
            const path = await askSavePath(`${safeFileStem(id)}.png`, [{ name: 'PNG', extensions: ['png'] }])
            if (!path) {
              URL.revokeObjectURL(url)
              showToast('Save cancelled', 'info')
              resolve()
              return
            }
            const bytes = new Uint8Array(await pngBlob.arrayBuffer())
            await writeBinaryFile({ path, contents: bytes })
            URL.revokeObjectURL(url)
            resolve()
          } catch (err) {
            URL.revokeObjectURL(url)
            reject(err)
          }
        }, 'image/png')
      }
      img.onerror = () => reject(new Error('failed to convert svg'))
    })
  }

  function scrollToHeading(id: string) {
    const el = document.getElementById(id)
    if (el) el.scrollIntoView({ behavior: 'smooth', block: 'start' })
  }

  async function copyCurrentFilePath() {
    if (!currentFile?.path) return
    try {
      await copyText(currentFile.path)
      showToast('File path copied', 'success')
    } catch {
      showToast('Could not copy file path', 'error')
    }
  }

  onMount(() => {
    void initialize()

    const timer = setInterval(async () => {
      if (!pluginSettings.autoRefresh || !selectedFilePath) return
      try {
        const modified = await api.getFileModified(selectedFilePath)
        if (modified > lastModifiedMs) await openFile(selectedFilePath)
      } catch {
        // no-op
      }
    }, 2200)

    return () => clearInterval(timer)
  })
</script>

<div class="h-screen overflow-hidden bg-slate-100 text-slate-900 transition-colors dark:bg-slate-950 dark:text-slate-100">
  <div class="flex h-screen overflow-hidden">
    <aside class={`flex h-full flex-col overflow-hidden border-r border-slate-200 bg-white/90 p-3 transition-all dark:border-slate-800 dark:bg-slate-900/80 ${sidebarCollapsed ? 'w-[76px]' : 'w-[260px]'}`}>
      <div class="shrink-0 space-y-3">
        <div class="flex items-center justify-between">
          {#if !sidebarCollapsed}
            <div class="flex items-center gap-2 font-semibold tracking-wide"><Sparkles class="h-5 w-5 text-brand-500" /> markd.rs</div>
          {/if}
          <button class="icon-btn" title={sidebarCollapsed ? 'Expand panel' : 'Collapse panel'} on:click={() => (sidebarCollapsed = !sidebarCollapsed)}>
            {#if sidebarCollapsed}<PanelLeftOpen class="h-4 w-4" />{:else}<PanelLeftClose class="h-4 w-4" />{/if}
          </button>
        </div>

        <div class="flex flex-wrap gap-2">
          <button class="icon-btn" title="Home" on:click={goHome}><Home class="h-4 w-4" /></button>
          <button class="icon-btn" title="Collections" on:click={openCollectionsHome}><Library class="h-4 w-4" /></button>
          <button class="icon-btn" title="Theme" on:click={() => applyTheme(!isDarkMode)}>{#if isDarkMode}<Sun class="h-4 w-4" />{:else}<Moon class="h-4 w-4" />{/if}</button>
          <button class="icon-btn" title="Open file" on:click={chooseSingleFile}><FileText class="h-4 w-4" /></button>
          <button class="icon-btn" title="Create collection" on:click={chooseCollection}><FolderPlus class="h-4 w-4" /></button>
          <button class="icon-btn" title="Rescan collection" on:click={rescanSelectedCollection}><RefreshCcw class="h-4 w-4" /></button>
          <button class={`icon-btn ${showExtensions ? 'border-brand-500 text-brand-600' : ''}`} title="Extensions" on:click={toggleExtensionsPanel}><Bolt class="h-4 w-4" /></button>
          <button class={`icon-btn ${showSettings ? 'border-brand-500 text-brand-600' : ''}`} title="Settings" on:click={toggleSettingsPanel}><Settings2 class="h-4 w-4" /></button>
        </div>
      </div>

      <div class="mt-3 min-h-0 flex-1 space-y-3 overflow-y-auto overflow-x-hidden">

      {#if !sidebarCollapsed}
        <section class="section-card section-search">
          <div class="section-head">
            <span class="flex items-center gap-2"><Search class="h-4 w-4" /> Search</span>
          </div>
          <label class="relative mb-2 block">
            <Search class="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-slate-400" />
            <input class="input pl-9" bind:value={searchText} placeholder="Search" />
          </label>
          <button class="btn-muted w-full" title="Search" on:click={runSearch}><FileSearch class="h-4 w-4" /> Search</button>
        </section>

        {#if searchResults.length > 0}
          <section class="section-card section-search section-card-active">
            <div class="section-head">
              <span>Results ({searchResults.length})</span>
            </div>
            <div class="max-h-[40vh] space-y-2 overflow-auto">
              {#each searchResults as item}
                <button class="row-item" title={item.path} on:click={() => openFile(item.path)}>
                  <div class="font-medium">{item.title}</div>
                  <div class="truncate text-xs text-slate-500 dark:text-slate-400">{item.relative_path}</div>
                  <div class="truncate text-xs text-slate-600 dark:text-slate-300">{item.snippet}</div>
                </button>
              {/each}
            </div>
          </section>
        {/if}
      {/if}

      {#if !sidebarCollapsed}
        <section class="section-card section-appdata">
          <div class="section-head mb-1">
            <span>App Data</span>
          </div>
          <div class="text-xs text-slate-600 dark:text-slate-300">~/.markd-rs</div>
          <div class="text-xs text-slate-500 dark:text-slate-400">state.json stores collections, recents, bookmarks</div>
        </section>
      {/if}

      {#if showSettings && !sidebarCollapsed}
        <section class="section-card section-settings section-card-active space-y-3">
          <div class="card-title"><Settings2 class="h-4 w-4" /> Settings</div>

          <div>
            <div class="mb-1 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">Auto Refresh Scan Interval</div>
            <input
              type="range"
              min="1"
              max="120"
              step="1"
              class="w-full"
              bind:value={refreshIntervalMinutes}
            />
            <div class="mt-1 text-xs text-slate-600 dark:text-slate-300">{refreshIntervalMinutes} minute(s)</div>
          </div>

          <div>
            <div class="mb-1 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">Labels / Keywords</div>
            <div class="max-h-52 space-y-2 overflow-auto">
              {#each labelRules as rule, i}
                <div class="rounded-lg border border-slate-200 p-2 dark:border-slate-700">
                  <input
                    class="input mb-2"
                    placeholder="Label (e.g. clojure)"
                    value={rule.label}
                    on:input={(e) => onLabelRuleNameInput(i, e)}
                  />
                  <input
                    class="input mb-2"
                    placeholder="Keywords comma separated"
                    value={labelKeywordsText(rule)}
                    on:input={(e) => onLabelRuleKeywordsInput(i, e)}
                  />
                  <button class="btn-muted w-full" on:click={() => removeLabelRule(i)}>
                    <Trash2 class="h-4 w-4" /> Remove
                  </button>
                </div>
              {/each}
            </div>
            <button class="btn-muted mt-2 w-full" on:click={addLabelRule}>
              <Plus class="h-4 w-4" /> Add Label
            </button>
          </div>

          <button class="btn-primary w-full" disabled={savingSettings} on:click={saveAppSettings}>
            <Save class="h-4 w-4" /> {savingSettings ? 'Saving...' : 'Save Settings'}
          </button>
        </section>
      {/if}

      {#if !sidebarCollapsed}
        <section class="section-card section-collections">
          <div class="section-head">
            <span class="flex items-center gap-2"><Library class="h-4 w-4" /> Collections</span>
            <button class="icon-btn h-7 w-7" title="Collapse or expand collections" on:click={() => (collectionsCollapsed = !collectionsCollapsed)}>
              {#if collectionsCollapsed}<ChevronRight class="h-4 w-4" />{:else}<ChevronDown class="h-4 w-4" />{/if}
            </button>
          </div>
          {#if !collectionsCollapsed}
            <div class="max-h-72 overflow-auto">
              <CollectionTree
                nodes={collectionTreeNodes}
                selectedRoot={selectedCollectionRoot}
                onSelectCollection={activateCollection}
                onRemoveCollection={removeCollection}
              />
            </div>
          {/if}
        </section>
      {/if}

      {#if showExtensions}
        <section class={`section-card section-extensions ${showExtensions ? 'section-card-active' : ''}`}>
          <div class="card-title"><Bolt class="h-4 w-4" /> {#if !sidebarCollapsed}Extensions{/if}</div>
          <div class="space-y-2">
            <button class="row-item flex items-center gap-3" on:click={() => togglePlugin('math')}>
              <Sigma class={`h-4 w-4 ${pluginSettings.math ? 'text-brand-600' : ''}`} />
              <div class="min-w-0 flex-1 text-left">
                <div class="text-sm font-medium">Math (KaTeX)</div>
                <div class="truncate text-xs text-slate-500 dark:text-slate-400">Render inline and block math expressions.</div>
              </div>
              <span class={`rounded-full px-2 py-0.5 text-xs ${pluginSettings.math ? 'bg-emerald-100 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-300' : 'bg-slate-200 text-slate-600 dark:bg-slate-700 dark:text-slate-300'}`}>{pluginSettings.math ? 'On' : 'Off'}</span>
            </button>

            <button class="row-item flex items-center gap-3" on:click={() => togglePlugin('tables')}>
              <Table2 class={`h-4 w-4 ${pluginSettings.tables ? 'text-brand-600' : ''}`} />
              <div class="min-w-0 flex-1 text-left">
                <div class="text-sm font-medium">Tables</div>
                <div class="truncate text-xs text-slate-500 dark:text-slate-400">Enable markdown table parsing and layout.</div>
              </div>
              <span class={`rounded-full px-2 py-0.5 text-xs ${pluginSettings.tables ? 'bg-emerald-100 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-300' : 'bg-slate-200 text-slate-600 dark:bg-slate-700 dark:text-slate-300'}`}>{pluginSettings.tables ? 'On' : 'Off'}</span>
            </button>

            <button class="row-item flex items-center gap-3" on:click={() => togglePlugin('mermaid')}>
              <Workflow class={`h-4 w-4 ${pluginSettings.mermaid ? 'text-brand-600' : ''}`} />
              <div class="min-w-0 flex-1 text-left">
                <div class="text-sm font-medium">Mermaid</div>
                <div class="truncate text-xs text-slate-500 dark:text-slate-400">Render diagrams and show export/zoom tools.</div>
              </div>
              <span class={`rounded-full px-2 py-0.5 text-xs ${pluginSettings.mermaid ? 'bg-emerald-100 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-300' : 'bg-slate-200 text-slate-600 dark:bg-slate-700 dark:text-slate-300'}`}>{pluginSettings.mermaid ? 'On' : 'Off'}</span>
            </button>

            <button class="row-item flex items-center gap-3" on:click={() => togglePlugin('toc')}>
              <ListTree class={`h-4 w-4 ${pluginSettings.toc ? 'text-brand-600' : ''}`} />
              <div class="min-w-0 flex-1 text-left">
                <div class="text-sm font-medium">Table of Contents</div>
                <div class="truncate text-xs text-slate-500 dark:text-slate-400">Generate floating heading navigation.</div>
              </div>
              <span class={`rounded-full px-2 py-0.5 text-xs ${pluginSettings.toc ? 'bg-emerald-100 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-300' : 'bg-slate-200 text-slate-600 dark:bg-slate-700 dark:text-slate-300'}`}>{pluginSettings.toc ? 'On' : 'Off'}</span>
            </button>

            <button class="row-item flex items-center gap-3" on:click={() => togglePlugin('code')}>
              <Code2 class={`h-4 w-4 ${pluginSettings.code ? 'text-brand-600' : ''}`} />
              <div class="min-w-0 flex-1 text-left">
                <div class="text-sm font-medium">Code Highlight</div>
                <div class="truncate text-xs text-slate-500 dark:text-slate-400">Highlight fenced code blocks by language.</div>
              </div>
              <span class={`rounded-full px-2 py-0.5 text-xs ${pluginSettings.code ? 'bg-emerald-100 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-300' : 'bg-slate-200 text-slate-600 dark:bg-slate-700 dark:text-slate-300'}`}>{pluginSettings.code ? 'On' : 'Off'}</span>
            </button>

            <button class="row-item flex items-center gap-3" on:click={() => togglePlugin('autoRefresh')}>
              <RefreshCcw class={`h-4 w-4 ${pluginSettings.autoRefresh ? 'text-brand-600' : ''}`} />
              <div class="min-w-0 flex-1 text-left">
                <div class="text-sm font-medium">Auto Refresh</div>
                <div class="truncate text-xs text-slate-500 dark:text-slate-400">Reload file when markdown changes on disk.</div>
              </div>
              <span class={`rounded-full px-2 py-0.5 text-xs ${pluginSettings.autoRefresh ? 'bg-emerald-100 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-300' : 'bg-slate-200 text-slate-600 dark:bg-slate-700 dark:text-slate-300'}`}>{pluginSettings.autoRefresh ? 'On' : 'Off'}</span>
            </button>
          </div>
        </section>
      {/if}

      {#if !sidebarCollapsed}
        <section class="section-card section-recents">
          <div class="section-head">
            <span class="flex items-center gap-2"><History class="h-4 w-4" /> Recent</span>
            <div class="flex items-center gap-1">
              <button class="icon-btn h-7 w-7" title="Clear recents" on:click={clearRecent}><RefreshCcw class="h-3.5 w-3.5" /></button>
              <button class="icon-btn h-7 w-7" title="Collapse or expand recent" on:click={() => (recentCollapsed = !recentCollapsed)}>
                {#if recentCollapsed}<ChevronRight class="h-4 w-4" />{:else}<ChevronDown class="h-4 w-4" />{/if}
              </button>
            </div>
          </div>
          {#if !recentCollapsed}
            <div class="max-h-56 space-y-2 overflow-auto">
              {#each recents as path}
                <div class="row-item space-y-1">
                  <button class="w-full text-left" title={path} on:click={() => openFile(path)}>
                    <div class="truncate font-medium">{fileLabel(path)}</div>
                    <div class="truncate text-xs text-slate-500 dark:text-slate-400">{path}</div>
                  </button>
                  {#if fileTags(path).length > 0}
                    <div class="flex flex-wrap gap-1">
                      {#each fileTags(path).slice(0, 3) as t}
                        <button class={`chip px-1.5 py-0.5 text-[10px] ${tagColorClass(t)}`} on:click={() => (activeTag = t)}>{t}</button>
                      {/each}
                    </div>
                  {/if}
                  <div class="flex items-center gap-1">
                    <button class="icon-btn h-6 w-6" title="Toggle bookmark" on:click={() => toggleBookmark(path)}>
                      <Star class={`h-3.5 w-3.5 ${bookmarks.includes(path) ? 'fill-yellow-400 text-yellow-500' : ''}`} />
                    </button>
                    <button class="icon-btn h-6 w-6" title="Remove from recents" on:click={() => removeRecent(path)}>
                      <Trash2 class="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </section>

        <section class="section-card section-bookmarks">
          <div class="section-head">
            <span class="flex items-center gap-2"><BookMarked class="h-4 w-4" /> Bookmarks</span>
            <button class="icon-btn h-7 w-7" title="Collapse or expand bookmarks" on:click={() => (bookmarksCollapsed = !bookmarksCollapsed)}>
              {#if bookmarksCollapsed}<ChevronRight class="h-4 w-4" />{:else}<ChevronDown class="h-4 w-4" />{/if}
            </button>
          </div>
          {#if !bookmarksCollapsed}
            <div class="mb-2 flex items-center gap-2">
              <input class="input" placeholder="New bookmark folder" bind:value={newBookmarkFolderName} />
              <button class="icon-btn h-9 w-9" title="Add folder" on:click={createBookmarkFolder}>
                <Plus class="h-4 w-4" />
              </button>
            </div>
            <div class="max-h-72 space-y-2 overflow-auto">
              {#each bookmarkFolders as folder}
                <div class="rounded-lg border border-slate-200 p-2 dark:border-slate-700">
                  <div class="mb-2 flex items-center justify-between text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-300">
                    <span>{folder.name}</span>
                    <button class="icon-btn h-6 w-6" title="Delete folder" on:click={() => deleteBookmarkFolder(folder.name)}>
                      <Trash2 class="h-3.5 w-3.5" />
                    </button>
                  </div>
                  <div class="space-y-2">
                    {#each folder.paths as path}
                      <div class="row-item space-y-2">
                        <button class="w-full text-left" title={path} on:click={() => openFile(path)}>{fileLabel(path)}</button>
                        <div class="flex items-center gap-2">
                          <select class="input" value={folderForBookmark(path)} on:change={(e) => onBookmarkFolderChange(path, e)}>
                            {#each bookmarkFolders as target}
                              <option value={target.name}>{target.name}</option>
                            {/each}
                          </select>
                          <button class="icon-btn h-6 w-6" title="Remove bookmark" on:click={() => toggleBookmark(path)}>
                            <Trash2 class="h-3.5 w-3.5" />
                          </button>
                        </div>
                      </div>
                    {/each}
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </section>
      {/if}
      </div>
    </aside>

    {#if selectedCollection && !filePanelCollapsed}
      <aside class="h-full w-[320px] overflow-hidden border-r border-slate-200 bg-slate-50/90 p-3 transition-all dark:border-slate-800 dark:bg-slate-900/70">
        <section class="card flex h-full flex-col overflow-hidden">
          <div class="mb-2 flex items-center justify-between text-sm font-semibold">
            <span class="truncate">{basename(selectedCollection.root)}</span>
            <div class="flex items-center gap-1">
              <span class="text-xs text-slate-500 dark:text-slate-400">{selectedCollection.files.length} files</span>
              <button class="icon-btn h-7 w-7" title="Collapse file list panel" on:click={() => (filePanelCollapsed = true)}>
                <ChevronDown class="h-4 w-4" />
              </button>
            </div>
          </div>

          <label class="relative mb-3 block">
            <Search class="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-slate-400" />
            <input class="input pl-9" bind:value={collectionFileSearch} placeholder="Search files" />
          </label>

          <div class="mb-3 flex flex-wrap gap-2">
            <button class:chip-active={!activeTag} class="chip" on:click={() => (activeTag = '')}>all</button>
            {#each selectedCollectionTags as t}
              <button class={`chip ${activeTag === t ? 'chip-active' : ''} ${tagColorClass(t)}`} on:click={() => (activeTag = t)}>{t}</button>
            {/each}
          </div>

          <div class="min-h-0 flex-1 overflow-auto">
            <FileTree
              nodes={fileTreeNodes}
              {selectedFilePath}
              {bookmarks}
              onOpenFile={openFile}
              onToggleBookmark={toggleBookmark}
            />
          </div>
        </section>
      </aside>
    {/if}

    <main class="flex h-full min-w-0 flex-1 flex-col gap-4 overflow-hidden p-4 lg:p-6">
      <section class="card">
        <div class="flex items-center justify-end gap-2">
          {#if selectedCollection && filePanelCollapsed}
            <button class="icon-btn" title="Expand file list panel" on:click={() => (filePanelCollapsed = false)}>
              <ChevronRight class="h-4 w-4" />
            </button>
          {/if}
          <button class="icon-btn" title="Manual refresh" disabled={!selectedFilePath} on:click={manualRefresh}><RefreshCcw class="h-4 w-4" /></button>
          <button class="icon-btn" title="Toggle bookmark" disabled={!selectedFilePath} on:click={() => toggleBookmark(selectedFilePath)}>
            {#if bookmarks.includes(selectedFilePath)}<Star class="h-4 w-4 fill-yellow-400 text-yellow-500" />{:else}<Bookmark class="h-4 w-4" />{/if}
          </button>
        </div>
      </section>

      {#if showHomeView}
        {#if recents.length > 0}
          <section class="card">
            <div class="mb-2 text-sm font-semibold">Recent Files</div>
            <div class="grid max-h-[50vh] grid-cols-1 gap-2 overflow-auto md:grid-cols-2">
              {#each recents as path}
                <div class="row-item space-y-2" title={path}>
                  <button class="w-full text-left" on:click={() => openFile(path)}>
                    <div class="font-medium">{fileLabel(path)}</div>
                    <div class="truncate text-xs text-slate-500 dark:text-slate-400">{path}</div>
                  </button>
                  {#if fileTags(path).length > 0}
                    <div class="flex flex-wrap gap-1">
                      {#each fileTags(path).slice(0, 4) as t}
                        <button class={`chip px-1.5 py-0.5 text-[10px] ${tagColorClass(t)}`} on:click={() => (activeTag = t)}>{t}</button>
                      {/each}
                    </div>
                  {/if}
                  <div class="flex items-center gap-1">
                    <button class="icon-btn h-6 w-6" title="Toggle bookmark" on:click={() => toggleBookmark(path)}>
                      <Star class={`h-3.5 w-3.5 ${bookmarks.includes(path) ? 'fill-yellow-400 text-yellow-500' : ''}`} />
                    </button>
                    <button class="icon-btn h-6 w-6" title="Remove from recents" on:click={() => removeRecent(path)}>
                      <Trash2 class="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>
              {/each}
            </div>
          </section>
        {:else}
          <section class="card text-sm text-slate-600 dark:text-slate-300">
            <div class="mb-2 font-semibold">Welcome</div>
            <div>No recent files yet. Create or open a collection to start.</div>
          </section>
        {/if}
      {:else if currentFile}
        <section class="card space-y-2">
          <h1 class="text-3xl font-semibold leading-tight">{currentFile.title}</h1>
          <div class="text-sm text-slate-500 dark:text-slate-400">{wordCount} words</div>
          <div class="flex items-center gap-2">
            <div class="truncate text-sm text-slate-600 dark:text-slate-300" title={currentFile.path}>{currentFile.path}</div>
            <button class="icon-btn h-7 w-7" title="Copy file path" on:click={copyCurrentFilePath}>
              <Copy class="h-4 w-4" />
            </button>
          </div>
          <div class="flex flex-wrap gap-2">
            {#each currentFile.tags as t}
              <button class={`chip ${tagColorClass(t)}`} on:click={() => (activeTag = t)}>#{t}</button>
            {/each}
          </div>
        </section>
      {/if}

      {#if toastMessage}
        <div class={`rounded-xl px-3 py-2 text-sm ${
          toastTone === 'success'
            ? 'border border-emerald-300 bg-emerald-50 text-emerald-700 dark:border-emerald-700/50 dark:bg-emerald-950/40 dark:text-emerald-300'
            : toastTone === 'error'
              ? 'border border-red-300 bg-red-50 text-red-700 dark:border-red-700/50 dark:bg-red-950/40 dark:text-red-300'
              : 'border border-slate-300 bg-white text-slate-700 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200'
        }`}>{toastMessage}</div>
      {/if}

      {#if error}
        <div class="rounded-xl border border-red-300 bg-red-50 px-3 py-2 text-sm text-red-700 dark:border-red-700/50 dark:bg-red-950/40 dark:text-red-300">{error}</div>
      {/if}

      <section class="relative min-h-0 flex-1">
        <article id={editorContainerId} class="markdown-body h-full min-h-0 overflow-auto rounded-2xl border border-slate-200 bg-white p-5 shadow-soft dark:border-slate-800 dark:bg-slate-900">{@html renderedHtml}</article>

        {#if pluginSettings.toc && toc.length > 0}
          <div class={`absolute right-3 top-3 rounded-xl border border-slate-200 bg-white/95 shadow-soft transition-all dark:border-slate-700 dark:bg-slate-900/95 ${tocCollapsed ? 'w-14 p-1.5' : 'w-72 p-3'}`}>
            {#if tocCollapsed}
              <div class="flex h-40 w-full flex-col items-center justify-between">
                <button class="icon-btn h-7 w-7" title="Expand contents" on:click={() => (tocCollapsed = false)}>
                  <ChevronRight class="h-4 w-4" />
                </button>
                <div class="flex h-16 w-full items-center justify-center overflow-hidden">
                  <div class="select-none whitespace-nowrap text-[11px] font-semibold leading-none tracking-normal text-slate-600 [transform:rotate(-90deg)] dark:text-slate-300">Contents</div>
                </div>
              </div>
            {:else}
              <div class="mb-2 flex items-center justify-between text-sm font-semibold">
                <span>Contents</span>
                <button class="icon-btn h-7 w-7" title="Collapse contents" on:click={() => (tocCollapsed = true)}>
                  <ChevronDown class="h-4 w-4" />
                </button>
              </div>
              <div class="max-h-64 space-y-1 overflow-auto">
                {#each toc as item}
                  <button class={`toc-item level-${item.level}`} on:click={() => scrollToHeading(item.id)}>{item.title}</button>
                {/each}
              </div>
            {/if}
          </div>
        {/if}
      </section>

      {#if loading}
        <div class="rounded-xl border border-slate-300 bg-slate-100 px-3 py-2 text-sm dark:border-slate-700 dark:bg-slate-800">Loading...</div>
      {/if}
    </main>
  </div>

  {#if confirmOpen}
    <div class="absolute inset-0 z-50 flex items-center justify-center bg-slate-950/50 p-4">
      <div class="w-full max-w-md rounded-2xl border border-slate-200 bg-white p-4 shadow-soft dark:border-slate-700 dark:bg-slate-900">
        <div class="mb-1 text-base font-semibold">{confirmTitle}</div>
        <div class="mb-4 text-sm text-slate-600 dark:text-slate-300">{confirmMessage}</div>
        <div class="flex justify-end gap-2">
          <button class="btn-muted" on:click={() => resolveConfirm(false)}>Cancel</button>
          <button class="btn-primary" on:click={() => resolveConfirm(true)}>{confirmButton}</button>
        </div>
      </div>
    </div>
  {/if}
</div>
