import MarkdownIt from 'markdown-it'
import markdownItKatex from 'markdown-it-katex'
import markdownItToc from 'markdown-it-table-of-contents'
import DOMPurify from 'dompurify'
import hljs from 'highlight.js'
import type { PluginSettings } from './types'

const defaultSettings: PluginSettings = {
  math: true,
  tables: true,
  mermaid: true,
  toc: true,
  code: true,
  autoRefresh: true,
}

export function loadPluginSettings(): PluginSettings {
  try {
    const raw = localStorage.getItem('markd-plugin-settings')
    if (!raw) return defaultSettings
    return { ...defaultSettings, ...(JSON.parse(raw) as Partial<PluginSettings>) }
  } catch {
    return defaultSettings
  }
}

export function savePluginSettings(settings: PluginSettings): void {
  localStorage.setItem('markd-plugin-settings', JSON.stringify(settings))
}

export function renderMarkdown(source: string, settings: PluginSettings): string {
  const md = new MarkdownIt({
    html: true,
    linkify: true,
    typographer: true,
    breaks: true,
    highlight(code: string, lang: string) {
      if (!settings.code) {
        return `<pre><code>${md.utils.escapeHtml(code)}</code></pre>`
      }

      if (lang === 'mermaid') {
        return `<pre><code class="language-mermaid">${md.utils.escapeHtml(code)}</code></pre>`
      }

      if (lang && hljs.getLanguage(lang)) {
        try {
          const highlighted = hljs.highlight(code, { language: lang }).value
          return `<pre><code class=\"hljs language-${lang}\">${highlighted}</code></pre>`
        } catch {
          return `<pre><code>${md.utils.escapeHtml(code)}</code></pre>`
        }
      }

      const highlighted = hljs.highlightAuto(code).value
      const langClass = lang ? ` language-${lang}` : ''
      return `<pre><code class=\"hljs${langClass}\">${highlighted}</code></pre>`
    },
  })

  if (!settings.tables) {
    md.disable(['table'])
  }

  if (settings.math) {
    md.use(markdownItKatex)
  }

  if (settings.toc) {
    md.use(markdownItToc, {
      includeLevel: [1, 2, 3],
      containerClass: 'md-toc-inline',
      listType: 'ul',
    })
  }

  const html = md.render(source)
  return DOMPurify.sanitize(html, {
    ADD_TAGS: ['iframe'],
    ADD_ATTR: ['allow', 'allowfullscreen', 'frameborder', 'scrolling'],
  })
}
