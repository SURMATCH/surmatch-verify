import { atom, read, update } from 'claude-code'
import type { EngineInterface, Register } from 'claude-code'

import type { Snapshot } from '../types'

// Progress band above the prompt: stage, DoD counts, and the user's own buttons (Confirm, Accept).
// Hide collapses it to a one-line stub with a Show button for this session.
// /surmatch-band [on|off] turns it fully off or on, and that choice persists across sessions.
const snap = atom({ plugin: 'surmatch-verify', key: 'snap' } as const, null)
const hidden = atom({ plugin: 'surmatch-verify', key: 'hidden' } as const, false)
const details = atom({ plugin: 'surmatch-verify', key: 'details' } as const, false)
const collapsed = atom({ plugin: 'surmatch-verify', key: 'collapsed' } as const, false)

const STAGE_COLOR = { define: 'warning', tests: 'warning', implement: 'suggestion', verify: 'suggestion', done: 'success' } as const
const ITEM = {
  pass: ['✓', 'success'],
  fail: ['✗', 'error'],
  awaiting_user: ['?', 'warning'],
  pending: ['·', undefined],
} as const

// The plugin's bin/ is only on the Bash tool's PATH, so when `surmatch` is not installed, run the bundled wrapper.
const BUNDLED = new URL('../scripts/surmatch', (import.meta as unknown as { url: string }).url).pathname
function sm($: EngineInterface, argv: string[]) {
  return $.process.run(['surmatch', ...argv]).catch(() => $.process.run(['sh', BUNDLED, ...argv])).catch(() => undefined)
}

async function refresh($: EngineInterface): Promise<void> {
  const r = await sm($, ['status', '--json'])
  let next: Snapshot | null = null
  if (r?.exitCode === 0) {
    try {
      const v = JSON.parse(r.stdout)
      next = v.active ? (v as Snapshot) : null
    } catch {
      next = null
    }
  }
  await update($, snap, () => next)
}

// The user's click runs the CLI directly: no agent sits between the person and the confirmation.
// On success the agent is told, so it neither asks again nor reruns the command (a turn once idle).
async function act($: EngineInterface, argv: string[], done: string, tell: string): Promise<void> {
  const r = await sm($, argv)
  const ok = r?.exitCode === 0
  $.ui.toast(ok ? done : `surmatch: ${(r?.stderr || 'could not run').trim().split('\n')[0]}`)
  await refresh($)
  if (ok) await $.prompt.submit({ text: tell }).catch(() => undefined)
}

async function setHidden($: EngineInterface, value: boolean): Promise<void> {
  await update($, hidden, () => value)
  await $.store.set('hidden', value)
}

export const register: Register = on => {
  on('session.start', async ($, e, next) => {
    const started = await next(e)
    await update($, hidden, () => false)
    if ((await $.store.get('hidden')) === true) await update($, hidden, () => true)
    await $.command.register({ name: 'surmatch-band', description: 'Show or hide the surmatch progress band: on, off, or toggle' })
    await refresh($)
    return started
  })

  on('command.run', { command: 'surmatch-band' }, async ($, e) => {
    const arg = e.args.trim()
    const value = arg === 'off' ? true : arg === 'on' ? false : !(await read($, hidden))
    await setHidden($, value)
    await update($, collapsed, () => false)
    if (!value) await refresh($)
    return { text: `surmatch band ${value ? 'off' : 'on'}` }
  })

  // Refresh after anything that can move the task: a surmatch command, or an edit to .surmatch/.
  on('tool.call', async ($, e, next) => {
    const result = await next(e)
    const text = JSON.stringify(e)
    if (text.includes('surmatch')) await refresh($)
    return result
  })

  on('turn.complete', async ($, e, next) => {
    await refresh($)
    return next(e)
  })

  on('ui.render', { component: 'AbovePrompt' }, async ($, e, next) => {
    const s = await read($, snap)
    if (e.props.hasSurvey || s === null || (await read($, hidden))) return next(e)
    // Other mods share this slot: draw theirs below ours instead of replacing it.
    const below = await next(e).catch(() => undefined)
    const { Box, Text, Button } = $.ui.resolve(e)
    const width = e.surface === 'terminal' ? e.props.bodyColumns : undefined
    if (await read($, collapsed)) {
      const stub = (
        <Box key="stub" flexDirection="row" alignItems="center" gap={2} width={width}>
          <Text wrap="truncate-end">
            <Text color={STAGE_COLOR[s.stage]}>●</Text> surmatch {s.task} {s.stage_num}/4
          </Text>
          <Button key="show" plain label="Show" onPress={() => update($, collapsed, () => false)} />
        </Box>
      )
      return below ? <Box flexDirection="column">{stub}{below}</Box> : stub
    }
    const open = await read($, details)
    const c = s.counts
    // The milestone being worked on: the first one not ticked yet.
    const now = s.milestones?.find(m => !m.done)

    const row = (
      <Box key="row" flexDirection="row" alignItems="center" gap={2} width={width}>
        <Text wrap="truncate-end">
          <Text color={STAGE_COLOR[s.stage]}>●</Text> surmatch {s.task}
        </Text>
        <Text bold wrap="truncate-end">
          {s.stage_num}/4 {s.stage}
        </Text>
        {s.plan?.total > 0 && (
          <Text color={s.plan.done === s.plan.total ? 'success' : 'suggestion'} wrap="truncate-end">
            ◆ {s.plan.done}/{s.plan.total}
            {now ? ` ${now.id} ${now.desc}` : ''}
          </Text>
        )}
        {c.total > 0 && (
          <Text color={c.pass === c.total ? 'success' : undefined}>
            ✓ {c.pass}/{c.total}
          </Text>
        )}
        {c.fail > 0 && <Text color="error">✗ {c.fail}</Text>}
        {c.awaiting_user > 0 && <Text color="warning">? {c.awaiting_user} need you</Text>}
        {s.blockers.length > 0 && <Text color="warning">! {s.blockers.length} blockers</Text>}
        <Box flexGrow={1} />
        {s.stage === 'tests' && !s.auto && (
          <Button key="confirm" label="Confirm DoD" variant="primary" onPress={() =>
              act(
                $,
                ['confirm'],
                'DoD confirmed: implement is open',
                'I confirmed the DoD with the Confirm DoD button, which already ran `surmatch confirm`: stage 3 (implement) is open and the DoD and tests are locked. Do not run it again or ask me to confirm. Continue with the plan.',
              )
            } />
        )}
        {(s.stage === 'implement' || s.stage === 'verify') && (
          <Button key="verify" plain label="Verify" onPress={() => $.command.run({ command: 'surmatch-verify:sm-verify', args: '' })} />
        )}
        <Button key="details" plain label={open ? 'Compact' : 'Details'} onPress={() => update($, details, x => !x)} />
        <Button key="hide" plain label="Hide" onPress={() => update($, collapsed, () => true)} />
      </Box>
    )

    const body = open ? (
      <Box key="details" flexDirection="column" width={width}>
        {(s.milestones ?? []).map(m => (
          <Box key={m.id} flexDirection="row" gap={1}>
            <Text color={m.done ? 'success' : m === now ? 'suggestion' : undefined}>{m.done ? '◆' : '◇'}</Text>
            <Text wrap="truncate-end">
              {m.id} {m.desc}
              {m.items.length > 0 ? ` (${m.items.join(', ')})` : ''}
            </Text>
          </Box>
        ))}
        {s.items.map(i => {
          const [mark, color] = ITEM[i.status]
          const canAccept = i.status === 'awaiting_user' || (i.kind === 'manual' && i.status === 'pending' && s.stage_num >= 3)
          return (
            <Box key={i.id} flexDirection="row" gap={1}>
              <Text color={color}>{mark}</Text>
              <Text wrap="truncate-end">
                {i.id} [{i.kind}] {i.desc}
              </Text>
              {canAccept && (
                <Button key={`accept-${i.id}`} plain label={`Accept ${i.id}`} onPress={() =>
                    act(
                      $,
                      ['mark', i.id, 'pass', '--by', 'user'],
                      `${i.id} accepted`,
                      `I accepted ${i.id} with the band's Accept button, which already ran \`surmatch mark ${i.id} pass --by user\`. Do not mark it again or ask me about it. Run \`surmatch verify\` if other items are settled.`,
                    )
                  } />
              )}
            </Box>
          )
        })}
        {s.blockers.map(b => (
          <Text key={b} color="warning" wrap="truncate-end">
            ! {b}
          </Text>
        ))}
        <Text dimColor wrap="truncate-end">
          next: {s.next}
        </Text>
      </Box>
    ) : null

    const mine = (
      <Box flexDirection="column">
        {row}
        {body}
      </Box>
    )
    return below ? (
      <Box flexDirection="column">
        {mine}
        {below}
      </Box>
    ) : (
      mine
    )
  })
}
