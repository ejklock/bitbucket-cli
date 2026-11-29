import assert from "node:assert/strict"
import { readFileSync } from "node:fs"
import { test } from "node:test"
import { fileURLToPath } from "node:url"
const mod: Record<string, any> = await import("./index.ts").catch((error: any) => {
  if (error?.code === "ERR_MODULE_NOT_FOUND" && String(error.message).includes("index.ts")) return {}
  throw error
})

const skillsDir = fileURLToPath(new URL("./skills", import.meta.url))
const defaultEntry = { type: "local", command: ["bitbucket", "mcp"] }

const run = async (config: Record<string, any>) => {
  assert.equal(typeof mod.server, "function", "the package exports a server plugin")
  const hooks = await mod.server()
  await hooks.config(config)
  return config
}

test("an empty config gets the default bitbucket server and the skills directory", async () => {
  const config = await run({})
  assert.deepEqual(config.mcp.bitbucket, defaultEntry)
  assert.deepEqual(config.skills.paths, [skillsDir])
})

test("a user bitbucket entry is left unchanged", async () => {
  const user = { type: "local", command: ["/opt/bitbucket", "mcp"], environment: { A: "1" }, enabled: false }
  const config = await run({ mcp: { bitbucket: structuredClone(user) } })
  assert.deepEqual(config.mcp.bitbucket, user)
})

test("another user MCP entry is left unchanged", async () => {
  const other = { type: "local", command: ["x"] }
  const config = await run({ mcp: { other: structuredClone(other) } })
  assert.deepEqual(config.mcp.other, other)
  assert.deepEqual(config.mcp.bitbucket, defaultEntry)
})

test("existing skills paths and keys are kept and the directory is appended", async () => {
  const config = await run({ skills: { paths: ["/a"], urls: ["u"] } })
  assert.deepEqual(config.skills, { paths: ["/a", skillsDir], urls: ["u"] })
})

test("running the hook twice changes nothing the second time", async () => {
  const config = await run({})
  const first = structuredClone(config)
  await run(config)
  assert.deepEqual(config, first)
  assert.deepEqual(config.skills.paths, [skillsDir])
})

test("a string mcp value is neither overwritten nor crashed on, and skills are still added", async () => {
  const config = await run({ mcp: "user-text" })
  assert.equal(config.mcp, "user-text")
  assert.deepEqual(config.skills.paths, [skillsDir])
})

test("a string skills value is neither overwritten nor crashed on, and the server is still added", async () => {
  const config = await run({ skills: "user-text" })
  assert.equal(config.skills, "user-text")
  assert.deepEqual(config.mcp.bitbucket, defaultEntry)
})

test("a string skills.paths value is left as written", async () => {
  const config = await run({ skills: { paths: "user-text" } })
  assert.equal(config.skills.paths, "user-text")
})

test("package.json exposes the skills to Pi and ships only index.ts, skills and the README", () => {
  const pkg = JSON.parse(readFileSync(new URL("./package.json", import.meta.url), "utf8"))
  assert.deepEqual(pkg.pi.skills, ["skills"])
  assert.deepEqual(pkg.files, ["index.ts", "skills", "README.md"])
  assert.equal(pkg.name, "bitbucket-agent")
})

const skillFile = fileURLToPath(new URL("./skills/bitbucket/SKILL.md", import.meta.url))

const runSetup = async (ctx: unknown) => {
  assert.equal(typeof mod.default?.setup, "function", "the package default-exports a setup function that OpenCode 2.x calls")
  await mod.default.setup(ctx)
}

const fakeContext = (existingMcp: Record<string, unknown> = {}, existingSkillIds: string[] = []) => {
  const sets: Array<[string, unknown]> = []
  const added: any[] = []
  const log: string[] = []
  const ctx = {
    mcp: {
      transform: async (edit: (editor: any) => void) => {
        // A macrotask, so it settles after any microtask-only transform would.
        await new Promise<void>((resolve) => setImmediate(resolve))
        edit({ get: (name: string) => existingMcp[name], set: (name: string, value: unknown) => sets.push([name, value]) })
        log.push("mcp")
      },
    },
    skill: {
      transform: async (edit: (draft: any) => void) => {
        await Promise.resolve()
        edit({
          add: (skill: any) => added.push(skill),
          remove: () => {},
          list: () => existingSkillIds.map((id) => ({ id })),
        })
        log.push("skill")
      },
    },
  }
  return { ctx, sets, added, log }
}

test("the default export is a v2 definition that also carries the v1 server factory", () => {
  assert.equal(mod.default?.id, "bitbucket-agent")
  assert.equal(typeof mod.default?.setup, "function")
  assert.equal(mod.default?.server, mod.server)
})

test("setup registers the default bitbucket server and resolves only after the transforms finish", async () => {
  const { ctx, sets, log } = fakeContext()
  await runSetup(ctx)
  assert.deepEqual(sets, [["bitbucket", defaultEntry]])
  assert.deepEqual(log, ["mcp", "skill"])
})

test("setup leaves a user bitbucket server untouched, whatever its value", async () => {
  const user = { type: "local", command: ["/opt/bitbucket", "mcp"], environment: { A: "1" }, enabled: false }
  const { ctx, sets } = fakeContext({ bitbucket: user, other: { type: "local", command: ["x"] } })
  await runSetup(ctx)
  assert.deepEqual(sets, [])
})

test("setup adds the bitbucket skill parsed from SKILL.md", async () => {
  const { ctx, added } = fakeContext()
  await runSetup(ctx)
  assert.equal(added.length, 1)
  const raw = readFileSync(skillFile, "utf8")
  const description = /^description: (.*)$/m.exec(raw)?.[1]
  assert.equal(added[0].id, "bitbucket")
  assert.equal(added[0].name, "bitbucket")
  assert.equal(added[0].description, description)
  assert.equal(added[0].path, skillFile)
  assert.equal(added[0].content, raw.slice(raw.indexOf("\n---\n", 4) + 5))
  assert.ok(!added[0].content.includes("name: bitbucket"))
  assert.ok(!added[0].content.startsWith("---"))
})

test("setup still adds the bitbucket skill when the user has only other skills", async () => {
  const { ctx, added } = fakeContext({}, ["other", "bitbucket-extra"])
  await runSetup(ctx)
  assert.deepEqual(added.map((skill) => skill.id), ["bitbucket"])
})

test("setup adds no skill when the user already has one with id bitbucket", async () => {
  const { ctx, added } = fakeContext({}, ["bitbucket"])
  await runSetup(ctx)
  assert.deepEqual(added, [])
})

test("the registered skill callback adds once to each fresh draft on reload", async () => {
  const callbacks: Array<(draft: any) => void> = []
  const ctx = {
    mcp: { transform: async () => {} },
    skill: { transform: async (edit: (draft: any) => void) => void callbacks.push(edit) },
  }
  await runSetup(ctx)
  assert.equal(callbacks.length, 1)
  const drafts = [[] as any[], [] as any[]]
  for (const added of drafts) callbacks[0]!({ add: (skill: any) => added.push(skill), remove: () => {}, list: () => added })
  assert.deepEqual(drafts.map((d) => d.length), [1, 1])
})
