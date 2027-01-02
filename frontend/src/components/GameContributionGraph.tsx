import { useEffect, useRef, useState, type KeyboardEvent } from 'react'
import type { CfGameSummary } from '../lib/api'
import { DropdownMenu } from './DropdownMenu'

const GROUP_SIZE = 10
const LEVEL_CLASSES = ['bg-gray-100', 'bg-green-200', 'bg-green-400', 'bg-green-600', 'bg-green-800']
const GROUP_CLASS = 'inset-ring-2 inset-ring-amber-500'
const PLAYED_CLASS = 'size-2 rounded-full bg-fuchsia-600 ring-1 ring-white'
const MAX_LEVEL = LEVEL_CLASSES.length - 1
const KEY_STEPS: Record<string, number> = {
  ArrowLeft: -1,
  ArrowRight: 1,
  ArrowUp: GROUP_SIZE,
  ArrowDown: -GROUP_SIZE,
}

interface HoveredGame {
  gameNumber: number
  x: number
  y: number
}

function levelFor(players: number, maxPlayers: number): number {
  if (maxPlayers <= MAX_LEVEL) return players
  return Math.ceil((players / maxPlayers) * MAX_LEVEL)
}

function legendLabels(maxPlayers: number): { level: number; label: string }[] {
  const countsByLevel = new Map<number, number[]>()
  for (let players = 0; players <= maxPlayers; players++) {
    const level = levelFor(players, maxPlayers)
    countsByLevel.set(level, [...(countsByLevel.get(level) ?? []), players])
  }
  return [...countsByLevel].map(([level, counts]) => {
    const first = counts[0]
    const last = counts[counts.length - 1]
    return { level, label: first === last ? `${first}` : `${first}–${last}` }
  })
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
      <div className="mb-4 flex justify-center md:justify-start">
        <DropdownMenu label="Options">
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
      <div className="mb-4 text-center text-xs text-gray-500 md:text-left">
        <div className="mb-1">Unique players</div>
        <div className="flex flex-wrap justify-center gap-x-3 gap-y-1 md:justify-start">
          {legendLabels(maxPlayers).map(({ level, label }) => (
            <span key={level} className="flex items-center gap-1 tabular-nums">
              <span className={`size-3.5 rounded-xs ${LEVEL_CLASSES[level]}`} />
              {label}
            </span>
          ))}
        </div>
        <div className="mt-1 flex items-center justify-center gap-1 md:justify-start">
          <span className={`size-3.5 rounded-xs ${GROUP_CLASS}`} />
          Group game
        </div>
        {highlightPlayed && (
          <div className="mt-1 flex items-center justify-center gap-1 md:justify-start">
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
        aria-label="Games by unique players"
        className="mx-auto w-fit pr-8 text-xs text-gray-500 tabular-nums md:mx-0 md:pr-0"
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
                    aria-label={`Game ${gameNumber}: ${describePlayers(players)}${game?.has_group ? ', group game' : ''}${markPlayed ? ', played by you' : ''}`}
                    className="group/cell size-6 cursor-pointer p-0.5 outline-none"
                    onClick={() => onSelect(gameNumber)}
                    onKeyDown={(e) => moveFocus(e, gameNumber)}
                    onMouseEnter={(e) => {
                      const rect = e.currentTarget.getBoundingClientRect()
                      setHovered({ gameNumber, x: rect.left + rect.width / 2, y: rect.top })
                    }}
                  >
                    <span
                      className={`flex size-full items-center justify-center rounded-xs group-hover/cell:ring-1 group-hover/cell:ring-black group-focus-visible/cell:ring-2 group-focus-visible/cell:ring-blue-600 ${selected ? 'ring-2 ring-black' : ''} ${game?.has_group ? GROUP_CLASS : ''} ${LEVEL_CLASSES[levelFor(players, maxPlayers)]}`}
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
          {hoveredGame && <div>Average score {hoveredGame.avg_score.toFixed(1)}</div>}
          {hoveredGame?.has_group && <div>Group game</div>}
        </div>
      )}
    </div>
  )
}
