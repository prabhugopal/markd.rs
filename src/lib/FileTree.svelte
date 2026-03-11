<script lang="ts">
  import { FileText, Folder, Star } from 'lucide-svelte'
  import type { TreeNode } from './tree'

  export let nodes: TreeNode[] = []
  export let selectedFilePath = ''
  export let bookmarks: string[] = []
  export let level = 0
  export let onOpenFile: (path: string) => void
  export let onToggleBookmark: (path: string) => void

  function handleBookmark(path?: string) {
    if (path) onToggleBookmark(path)
  }
</script>

<div class="space-y-1">
  {#each nodes as node (node.id)}
    {#if node.kind === 'folder'}
      <details class="space-y-1">
        <summary class="row-item flex cursor-pointer items-center gap-2" style={`padding-left: ${0.5 + level * 0.75}rem`}>
          <Folder class="h-4 w-4 text-amber-500" />
          <span class="truncate">{node.name}</span>
        </summary>

        {#if node.children && node.children.length > 0}
          <div class="mt-1">
            <svelte:self
              nodes={node.children}
              {selectedFilePath}
              {bookmarks}
              level={level + 1}
              {onOpenFile}
              {onToggleBookmark}
            />
          </div>
        {/if}
      </details>
    {:else}
      <div
        class:selected={selectedFilePath === node.path}
        class="row-item flex items-start gap-2"
        style={`padding-left: ${0.5 + level * 0.75}rem`}
        role="button"
        tabindex="0"
        on:click={() => node.path && onOpenFile(node.path)}
        on:keydown={(e) => (e.key === 'Enter' || e.key === ' ') && node.path && onOpenFile(node.path)}
      >
        <div class="min-w-0 flex-1 text-left">
          <div class="flex items-center gap-2">
            <FileText class="h-4 w-4 text-slate-500" />
            <span class="truncate">{node.title || node.name}</span>
          </div>
          {#if node.tags && node.tags.length > 0}
            <div class="mt-1 flex flex-wrap gap-1">
              {#each node.tags.slice(0, 3) as tag}
                <span class="rounded-full bg-slate-200 px-1.5 py-0.5 text-[10px] uppercase tracking-wide text-slate-700 dark:bg-slate-700 dark:text-slate-200">{tag}</span>
              {/each}
            </div>
          {/if}
        </div>
        {#if node.path}
          <button class="icon-btn h-6 w-6" title="Toggle bookmark" on:click|stopPropagation={() => handleBookmark(node.path)}>
            <Star class={`h-3.5 w-3.5 ${bookmarks.includes(node.path ?? '') ? 'fill-yellow-400 text-yellow-500' : ''}`} />
          </button>
        {/if}
      </div>
    {/if}
  {/each}
</div>
