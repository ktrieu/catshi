import { useEffect, useId, useRef, useState, type KeyboardEvent } from 'react'
import type { CfGameSummary } from '../lib/api'
import { DropdownMenu } from './DropdownMenu'

const GROUP_SIZE = 10
const LEVEL_CLASSES = ['bg-gray-100', 'bg-green-200', 'bg-green-400', 'bg-green-600', 'bg-green-800']
const GROUP_CLASS = 'inset-ring-2 inset-ring-amber-500'
const PLAYED_CLASS = 'size-2 rounded-full bg-fuchsia-600 ring-1 ring-white'
const MAX_LEVEL = LEVEL_CLASSES.length - 1
const MAX_SCORE = 10
const COLOR_SCALES = [
  { value: 'players', label: 'Number of players' },
  { value: 'median', label: 'Median score' },
  { value: 'max', label: 'Max score' },
] as const
const KEY_STEPS: Record<string, number> = {
  ArrowLeft: -1,
  ArrowRight: 1,
  ArrowUp: GROUP_SIZE,
  ArrowDown: -GROUP_SIZE,
}

type ColorScale = (typeof COLOR_SCALES)[number]['value']

interface HoveredGame {
  gameNumber: number
  x: number
  y: number
}

function playersLevel(players: number, maxPlayers: number): number {
  if (maxPlayers <= MAX_LEVEL) return players
  return Math.ceil((players / maxPlayers) * MAX_LEVEL)
}

function scoreLevel(score: number): number {
  return Math.max(1, Math.ceil((score / MAX_SCORE) * MAX_LEVEL))
}

function levelFor(game: CfGameSummary | undefined, scale: ColorScale, maxPlayers: number): number {
  if (!game) return 0
  if (scale === 'median') return scoreLevel(game.median_score)
  if (scale === 'max') return scoreLevel(game.max_score)
  return playersLevel(game.unique_players, maxPlayers)
}

function describeScore(game: CfGameSummary | undefined, scale: ColorScale): string {
  if (!game || scale === 'players') return ''
  return scale === 'median'
    ? `, median score ${game.median_score.toFixed(1)}`
    : `, max score ${game.max_score.toFixed(1)}`
}

function describePlayers(players: number): string {
  if (players === 0) return 'No players'
  return `${players} ${players === 1 ? 'player' : 'players'}`
}

export function GameContributionGraph({
  games,
  selectedGame,
  onSelect,
}: {
  games: CfGameSummary[]
  selectedGame: number
  onSelect: (gameNumber: number) => void
}) {
  const gridRef = useRef<HTMLDivElement>(null)
  const [hovered, setHovered] = useState<HoveredGame | null>(null)
  const colorScaleName = useId()
  const [colorScale, setColorScale] = useState<ColorScale>('players')
  const [highlightPlayed, setHighlightPlayed] = useState(false)

  const gamesByNumber = new Map(games.map((g) => [g.game_number, g]))
  const latestGame = games.reduce((max, g) => Math.max(max, g.game_number), 0)
  const earliestGame = games.reduce((min, g) => Math.min(min, g.game_number), latestGame)
  const maxPlayers = games.reduce((max, g) => Math.max(max, g.unique_players), 0)
  const latestGroup = Math.floor(latestGame / GROUP_SIZE)
  const earliestGroup = Math.floor(earliestGame / GROUP_SIZE)
  const hoveredGame = hovered && gamesByNumber.get(hovered.gameNumber)

  useEffect(() => {
    gridRef.current?.querySelector('[aria-pressed="true"]')?.scrollIntoView({ block: 'nearest' })
  }, [])

  const moveFocus = (e: KeyboardEvent, gameNumber: number) => {
    const step = KEY_STEPS[e.key]
    if (!step) return
    e.preventDefault()
    const next = gameNumber + step
    if (next < earliestGame || next > latestGame) return
    gridRef.current?.querySelector<HTMLButtonElement>(`[data-game="${next}"]`)?.focus()
  }

  return (
    <div className="w-fit">
      <div className="mb-3 md:mb-4">
        <DropdownMenu label="Options">
          <fieldset className="mb-1 border-b border-gray-200 pb-1">
            <legend className="px-2 pt-1 text-xs text-gray-500">Color by</legend>
            {COLOR_SCALES.map(({ value, label }) => (
              <label
                key={value}
                className="flex cursor-pointer items-center gap-2 rounded px-2 py-1.5 whitespace-nowrap hover:bg-gray-100"
              >
                <input
                  type="radio"
                  name={colorScaleName}
                  value={value}
                  checked={colorScale === value}
                  onChange={() => setColorScale(value)}
                />
                {label}
              </label>
            ))}
          </fieldset>
          <label className="flex cursor-pointer items-center gap-2 rounded px-2 py-1.5 whitespace-nowrap hover:bg-gray-100">
            <input
              type="checkbox"
              checked={highlightPlayed}
              onChange={(e) => setHighlightPlayed(e.target.checked)}
            />
            Highlight games I've played
          </label>
        </DropdownMenu>
      </div>
      <div className="mb-4 flex items-center gap-3 text-xs text-gray-500">
        <div className="flex items-center gap-1">
          <span className={`size-3.5 rounded-xs ${GROUP_CLASS}`} />
          Group game
        </div>
        {highlightPlayed && (
          <div className="flex items-center gap-1">
            <span className="flex size-3.5 items-center justify-center">
              <span className={PLAYED_CLASS} />
            </span>
            Played by you
          </div>
        )}
      </div>
      <div
        ref={gridRef}
        role="group"
        aria-label={`Games by ${COLOR_SCALES.find((s) => s.value === colorScale)?.label.toLowerCase()}`}
        className="w-fit text-xs text-gray-500 tabular-nums"
        onMouseLeave={() => setHovered(null)}
      >
        <div className="flex pl-8" aria-hidden="true">
          {Array.from({ length: GROUP_SIZE }, (_, digit) => (
            <div key={digit} className="w-6 pb-1 text-center">
              {digit}
            </div>
          ))}
        </div>
        {Array.from({ length: latestGroup - earliestGroup + 1 }, (_, row) => {
          const group = latestGroup - row
          return (
            <div key={group} className="flex h-6 items-center">
              <div className="w-8 pr-2 text-right" aria-hidden="true">
                {group}
              </div>
              {Array.from({ length: GROUP_SIZE }, (_, digit) => {
                const gameNumber = group * GROUP_SIZE + digit
                if (gameNumber < earliestGame || gameNumber > latestGame) {
                  return <div key={digit} className="size-6" />
                }
                const game = gamesByNumber.get(gameNumber)
                const players = game?.unique_players ?? 0
                const selected = gameNumber === selectedGame
                const markPlayed = highlightPlayed && !!game?.played_by_user
                return (
                  <button
                    key={digit}
                    type="button"
                    data-game={gameNumber}
                    tabIndex={selected ? 0 : -1}
                    aria-pressed={selected}
                    aria-label={`Game ${gameNumber}: ${describePlayers(players)}${describeScore(game, colorScale)}${game?.has_group ? ', group game' : ''}${markPlayed ? ', played by you' : ''}`}
                    className="group/cell size-6 cursor-pointer p-0.5 outline-none"
                    onClick={() => onSelect(gameNumber)}
                    onKeyDown={(e) => moveFocus(e, gameNumber)}
                    onMouseEnter={(e) => {
                      const rect = e.currentTarget.getBoundingClientRect()
                      setHovered({ gameNumber, x: rect.left + rect.width / 2, y: rect.top })
                    }}
                  >
                    <span
                      className={`flex size-full items-center justify-center rounded-xs group-hover/cell:ring-1 group-hover/cell:ring-black group-focus-visible/cell:ring-2 group-focus-visible/cell:ring-blue-600 ${selected ? 'ring-2 ring-black' : ''} ${game?.has_group ? GROUP_CLASS : ''} ${LEVEL_CLASSES[levelFor(game, colorScale, maxPlayers)]}`}
                    >
                      {markPlayed && <span className={PLAYED_CLASS} />}
                    </span>
                  </button>
                )
              })}
            </div>
          )
        })}
      </div>
      {hovered && (
        <div
          className="pointer-events-none fixed z-20 w-36 -translate-x-1/2 -translate-y-full rounded bg-gray-900 px-2 py-1 text-center text-xs text-white"
          style={{
            left: `clamp(5rem, ${hovered.x}px, calc(100vw - 5rem))`,
            top: hovered.y - 4,
          }}
        >
          <div className="font-semibold">Game #{hovered.gameNumber}</div>
          <div>{describePlayers(hoveredGame?.unique_players ?? 0)}</div>
          {hoveredGame && (
            <>
              <div>Average score {hoveredGame.avg_score.toFixed(1)}</div>
              <div>Median score {hoveredGame.median_score.toFixed(1)}</div>
              <div>Max score {hoveredGame.max_score.toFixed(1)}</div>
            </>
          )}
          {hoveredGame?.has_group && <div>Group game</div>}
        </div>
      )}
    </div>
  )
}
