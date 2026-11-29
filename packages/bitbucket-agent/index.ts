import { readFileSync } from "node:fs"
import { fileURLToPath } from "node:url"

type McpEntry = { type: "local"; command: string[] } & Record<string, unknown>
type OpencodeConfig = {
  mcp?: unknown
  skills?: unknown
}

type McpEditor = {
  get(name: string): unknown
  set(name: string, config: McpEntry): void
}
type Skill = { id: string; name: string; description?: string; path: string; content: string }
type SkillDraft = { add(skill: Skill): void; list(): Array<{ id: string }> }
type PluginContext = {
  mcp: { transform(edit: (editor: McpEditor) => void): Promise<unknown> }
  skill: { transform(edit: (draft: SkillDraft) => void): Promise<unknown> }
}

const skillsDir = fileURLToPath(new URL("./skills", import.meta.url))
const skillFile = fileURLToPath(new URL("./skills/bitbucket/SKILL.md", import.meta.url))

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value)

const defaultEntry: McpEntry = { type: "local", command: ["bitbucket", "mcp"] }

// OpenCode can register an MCP server and a skills directory only by mutating
// the merged config in the `config` hook. A user's own `bitbucket` entry wins
// over the default, and the skills directory is listed once however often the
// hook runs. A value of the wrong type is the user's to fix: it is left as
// written rather than overwritten.
export const server = async () => ({
  config: async (config: OpencodeConfig): Promise<void> => {
    if (config.mcp === undefined) config.mcp = {}
    if (isRecord(config.mcp) && !("bitbucket" in config.mcp)) config.mcp.bitbucket = { ...defaultEntry }

    if (config.skills === undefined) config.skills = {}
    if (!isRecord(config.skills)) return
    if (config.skills.paths === undefined) config.skills.paths = []
    if (Array.isArray(config.skills.paths) && !config.skills.paths.includes(skillsDir)) config.skills.paths.push(skillsDir)
  },
})

const frontmatterValue = (frontmatter: string, key: string): string | undefined =>
  new RegExp(`^${key}:[ \\t]*(.*)$`, "m").exec(frontmatter)?.[1]?.trim()

// The v2 skill editor takes a parsed skill rather than a directory, so the
// single SKILL.md is split into its two single-line frontmatter keys and body.
const readSkill = (): Skill => {
  const raw = readFileSync(skillFile, "utf8")
  const match = /^---\r?\n([\s\S]*?)\r?\n---\r?\n?([\s\S]*)$/.exec(raw)
  const frontmatter = match?.[1] ?? ""
  return {
    id: "bitbucket",
    name: frontmatterValue(frontmatter, "name") ?? "bitbucket",
    description: frontmatterValue(frontmatter, "description"),
    path: skillFile,
    content: match?.[2] ?? raw,
  }
}

// OpenCode 2.x registers through editors handed to `transform`, never a config
// object. The MCP server goes first so an unreadable SKILL.md cannot block it.
// A user's own `bitbucket` server or skill wins over the package's.
export default {
  id: "bitbucket-agent",
  server,
  async setup(ctx: PluginContext): Promise<void> {
    await ctx.mcp.transform((editor) => {
      if (editor.get("bitbucket") === undefined) editor.set("bitbucket", { ...defaultEntry })
    })
    const skill = readSkill()
    await ctx.skill.transform((draft) => {
      if (!draft.list().some((existing) => existing.id === skill.id)) draft.add(skill)
    })
  },
}
