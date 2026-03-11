import type { Collection } from './types'

export type CollectionTreeNode = {
  id: string
  name: string
  kind: 'folder' | 'collection'
  root?: string
  children?: CollectionTreeNode[]
}

function basename(path: string): string {
  const parts = path.split('/').filter(Boolean)
  return parts[parts.length - 1] ?? path
}

function parentAndBase(path: string): string {
  const parts = path.split('/').filter(Boolean)
  if (parts.length < 2) return basename(path)
  return `${parts[parts.length - 2]}/${parts[parts.length - 1]}`
}

export function buildCollectionTree(collections: Collection[]): CollectionTreeNode[] {
  const counts = new Map<string, number>()
  for (const collection of collections) {
    const base = basename(collection.root)
    counts.set(base, (counts.get(base) ?? 0) + 1)
  }

  return collections
    .map((collection) => {
      const base = basename(collection.root)
      const name = (counts.get(base) ?? 0) > 1 ? parentAndBase(collection.root) : base
      return {
        id: `collection:${collection.root}`,
        name,
        kind: 'collection' as const,
        root: collection.root,
        children: [],
      }
    })
    .sort((a, b) => a.name.localeCompare(b.name))
}
