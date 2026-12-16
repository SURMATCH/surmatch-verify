// OpenCode plugin: copy to .opencode/plugin/surmatch.js.
// - Blocks file edits until the DoD is confirmed (surmatch gate).
// - Shows a toast when task progress changes. Turn it off with SURMATCH_BAND=off.
// shortcut: client.tui.showToast follows OpenCode's SDK as of 2026; if toasts never show, check its plugin docs.
export const Surmatch = async ({ $, client }) => {
  let last = ""
  return {
    "tool.execute.before": async (input, output) => {
      if (!["edit", "write", "patch"].includes(input.tool)) return
      const path = output.args?.filePath ?? output.args?.path
      if (!path) return
      const r = await $`surmatch gate ${path}`.nothrow().quiet()
      if (r.exitCode !== 0) throw new Error(r.stderr.toString())
    },
    "tool.execute.after": async () => {
      if (process.env.SURMATCH_BAND === "off") return
      const line = (await $`surmatch status --line`.nothrow().quiet()).stdout.toString().trim()
      if (line && line !== last) {
        last = line
        await client.tui.showToast({ body: { message: line, variant: "info" } }).catch(() => {})
      }
    },
  }
}
