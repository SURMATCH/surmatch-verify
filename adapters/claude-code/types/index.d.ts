export type Item = { id: string; kind: 'auto' | 'judge' | 'manual'; status: 'pass' | 'fail' | 'awaiting_user' | 'pending'; desc: string }

/** `surmatch status --json` for the active task, or null when there is none or the CLI is missing. */
export type Snapshot = {
  task: string
  stage: 'define' | 'tests' | 'implement' | 'verify' | 'done'
  stage_num: number
  auto: boolean
  counts: { total: number; pass: number; fail: number; awaiting_user: number; pending: number }
  items: Item[]
  blockers: string[]
  next: string
}

declare module 'claude-code' {
  interface PluginState {
    'surmatch-verify': { snap: Snapshot | null; hidden: boolean; details: boolean; collapsed: boolean }
  }
}
