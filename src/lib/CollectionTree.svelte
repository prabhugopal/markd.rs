<script lang="ts">
  import { Folder, FolderGit2, Trash2 } from 'lucide-svelte'
  import type { CollectionTreeNode } from './collection-tree'

  export let nodes: CollectionTreeNode[] = []
  export let selectedRoot = ''
  export let level = 0
  export let onSelectCollection: (root: string) => void
  export let onRemoveCollection: (root: string) => void

  function removeRoot(root?: string) {
    if (!root) return
    onRemoveCollection(root)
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
              {selectedRoot}
              level={level + 1}
              {onSelectCollection}
              {onRemoveCollection}
            />
          </div>
        {/if}
      </details>
    {:else}
      <div class:selected={selectedRoot === node.root} class="row-item flex items-center gap-2" style={`padding-left: ${0.5 + level * 0.75}rem`}>
        <button class="flex min-w-0 flex-1 items-center gap-2 text-left" on:click={() => node.root && onSelectCollection(node.root)}>
          <FolderGit2 class="h-4 w-4 text-brand-600" />
          <span class="truncate">{node.name}</span>
        </button>
        {#if node.root}
          <button class="icon-btn h-6 w-6" title="Remove collection" on:click|stopPropagation={() => removeRoot(node.root)}>
            <Trash2 class="h-3.5 w-3.5" />
          </button>
        {/if}
      </div>
    {/if}
  {/each}
</div>
