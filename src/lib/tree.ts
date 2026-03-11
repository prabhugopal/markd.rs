import type { FileEntry } from './types'

export type TreeNode = {
  id: string
  name: string
  kind: 'folder' | 'file'
  path?: string
  title?: string
  tags?: string[]
  children?: TreeNode[]
}

type MutableTreeNode = TreeNode & { children: MutableTreeNode[] }

function sortNodes(nodes: MutableTreeNode[]): MutableTreeNode[] {
  nodes.sort((a, b) => {
    if (a.kind !== b.kind) return a.kind === 'file' ? -1 : 1
    return a.name.localeCompare(b.name)
  })

  for (const node of nodes) {
    if (node.children.length > 0) sortNodes(node.children)
  }

  return nodes
}

export function buildFileTree(files: FileEntry[], query: string, activeTag: string): TreeNode[] {
  const normalizedQuery = query.trim().toLowerCase()
  const root: MutableTreeNode[] = []

  for (const file of files) {
    if (activeTag && !file.tags.includes(activeTag)) continue

    const searchable = `${file.relative_path} ${file.title}`.toLowerCase()
    if (normalizedQuery && !searchable.includes(normalizedQuery)) continue

    const parts = file.relative_path.split('/').filter(Boolean)
    let current = root
    let folderPath = ''

    for (let i = 0; i < parts.length; i++) {
      const part = parts[i]
      const isFile = i === parts.length - 1

      if (isFile) {
        current.push({
          id: `file:${file.path}`,
          name: part,
          kind: 'file',
          path: file.path,
          title: file.title,
          tags: file.tags,
          children: [],
        })
      } else {
        folderPath = folderPath ? `${folderPath}/${part}` : part
        let folder = current.find((n) => n.kind === 'folder' && n.id === `folder:${folderPath}`)
        if (!folder) {
          folder = {
            id: `folder:${folderPath}`,
            name: part,
            kind: 'folder',
            children: [],
          }
          current.push(folder)
        }
        current = folder.children
      }
    }
  }

  return sortNodes(root)
}
