import { useQuery } from '@tanstack/react-query'
import { cfGameQueryOptions, type CfGameSummary, type CfQuestionResult } from '../lib/api'

const RESULT_EMOJI: Record<CfQuestionResult, string> = { cat: '🐈', fish: '🐟', egg: '🥚' }
const RESULT_SCORE: Record<CfQuestionResult, number> = { cat: 1, fish: 0, egg: 0.5 }

function scoreOf(results: CfQuestionResult[]): number {
  return results.reduce((total, result) => total + RESULT_SCORE[result], 0)
}

export function GameResults({
  gameNumber,
  summary,
}: {
  gameNumber: number
  summary: CfGameSummary | undefined
}) {
  const { data, isPending, isError } = useQuery({
    ...cfGameQueryOptions(gameNumber),
    enabled: !!summary,
  })
  const entries = data?.entries
    .map((entry) => ({ ...entry, score: scoreOf(entry.results) }))
    .sort((a, b) => b.score - a.score || a.user.name.localeCompare(b.user.name))

  return (
    <div className="p-4 md:p-0">
      <h2 className="text-2xl font-bold">Game #{gameNumber}</h2>
      {!summary && <p className="mt-1 text-gray-500">Nobody played this game.</p>}
      {summary && (
        <p className="mt-1 text-gray-500">
          {summary.unique_players} {summary.unique_players === 1 ? 'player' : 'players'}, average
          score {summary.avg_score.toFixed(1)}
        </p>
      )}
      {summary && isPending && <p className="mt-4 text-gray-500">Loading results…</p>}
      {isError && <p className="mt-4 text-red-600">Failed to load results.</p>}
      {entries && (
        <ul className="mt-4 divide-y divide-gray-200 border-y border-gray-200">
          {entries.map((entry) => (
            <li
              key={`${entry.message_url}-${entry.user.id}`}
              className="flex flex-wrap items-center gap-x-4 gap-y-1 py-3"
            >
              <span className="flex min-w-0 flex-1 basis-40 items-center gap-2">
                <a
                  href={entry.message_url}
                  target="_blank"
                  rel="noreferrer"
                  className="truncate font-semibold"
                >
                  {entry.user.name}
                </a>
                {entry.grouped && (
                  <span className="rounded-full bg-amber-100 px-2 py-0.5 text-xs font-medium text-amber-900">
                    Group
                  </span>
                )}
              </span>
              <span
                role="img"
                aria-label={entry.results.join(', ')}
                className="whitespace-nowrap text-lg"
              >
                {entry.results.map((result) => RESULT_EMOJI[result]).join('')}
              </span>
              <span className="w-16 text-right font-semibold tabular-nums">{entry.score}/10</span>
            </li>
          ))}
        </ul>
      )}
    </div>
  )
}
