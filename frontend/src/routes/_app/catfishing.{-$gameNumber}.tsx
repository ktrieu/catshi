import { useQuery } from '@tanstack/react-query'
import { createFileRoute, redirect } from '@tanstack/react-router'
import { useState } from 'react'
import { BottomSheet } from '../../components/BottomSheet'
import { GameContributionGraph } from '../../components/GameContributionGraph'
import { GameResults } from '../../components/GameResults'
import { cfGameSummariesQueryOptions, type CfGameSummary } from '../../lib/api'
import { useMediaQuery } from '../../lib/useMediaQuery'

export const Route = createFileRoute('/_app/catfishing/{-$gameNumber}')({
  beforeLoad: ({ params }) => {
    if (params.gameNumber !== undefined && !/^[1-9]\d{0,8}$/.test(params.gameNumber)) {
      throw redirect({
        to: '/catfishing/{-$gameNumber}',
        params: { gameNumber: undefined },
        replace: true,
      })
    }
  },
  head: ({ params }) => ({
    meta: [
      {
        title: params.gameNumber
          ? `Catfishing #${params.gameNumber} | Catshi`
          : 'Catfishing | Catshi',
      },
    ],
  }),
  component: Catfishing,
})

function Catfishing() {
  const { data: games, isPending, isError } = useQuery(cfGameSummariesQueryOptions)

  return (
    <section className="py-6">
      <h1 className="text-3xl font-bold mb-6">CATFISHING</h1>
      {isPending && <p className="text-gray-500">Loading games…</p>}
      {isError && <p className="text-red-600">Failed to load games.</p>}
      {games?.length === 0 && <p>No games yet.</p>}
      {!!games?.length && <GameBrowser games={games} />}
    </section>
  )
}

function GameBrowser({ games }: { games: CfGameSummary[] }) {
  const isDesktop = useMediaQuery('(min-width: 768px)')
  const params = Route.useParams()
  const navigate = Route.useNavigate()
  const linkedGame = params.gameNumber ? Number(params.gameNumber) : null
  const [lastLinkedGame, setLastLinkedGame] = useState(linkedGame)
  if (linkedGame !== null && linkedGame !== lastLinkedGame) setLastLinkedGame(linkedGame)

  const latestGame = Math.max(...games.map((g) => g.game_number))
  const selectedGame = linkedGame ?? (isDesktop ? null : lastLinkedGame) ?? latestGame

  const results = (
    <GameResults
      gameNumber={selectedGame}
      summary={games.find((g) => g.game_number === selectedGame)}
    />
  )

  return (
    <div className="flex items-start gap-12">
      <GameContributionGraph
        games={games}
        selectedGame={selectedGame}
        onSelect={(gameNumber) =>
          navigate({
            to: '/catfishing/{-$gameNumber}',
            params: { gameNumber: String(gameNumber) },
            replace: gameNumber === linkedGame,
            resetScroll: false,
          })
        }
      />
      {isDesktop ? (
        <aside className="sticky top-6 max-h-[calc(100vh-3rem)] min-w-0 max-w-2xl flex-1 overflow-y-auto">
          {results}
        </aside>
      ) : (
        <BottomSheet
          open={linkedGame !== null}
          onClose={() =>
            navigate({
              to: '/catfishing/{-$gameNumber}',
              params: { gameNumber: undefined },
              replace: true,
              resetScroll: false,
            })
          }
        >
          {results}
        </BottomSheet>
      )}
    </div>
  )
}
