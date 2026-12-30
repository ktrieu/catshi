import { useQuery } from '@tanstack/react-query'
import { createFileRoute } from '@tanstack/react-router'
import { useState } from 'react'
import { BottomSheet } from '../../components/BottomSheet'
import { GameContributionGraph } from '../../components/GameContributionGraph'
import { GameResults } from '../../components/GameResults'
import { cfGameSummariesQueryOptions, type CfGameSummary } from '../../lib/api'
import { useMediaQuery } from '../../lib/useMediaQuery'

export const Route = createFileRoute('/_app/catfishing')({
  head: () => ({ meta: [{ title: 'Catfishing | Catshi' }] }),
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
  const [selected, setSelected] = useState<number | null>(null)
  const [sheetOpen, setSheetOpen] = useState(false)
  const selectedGame = selected ?? Math.max(...games.map((g) => g.game_number))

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
        onSelect={(gameNumber) => {
          setSelected(gameNumber)
          setSheetOpen(true)
        }}
      />
      {isDesktop ? (
        <aside className="sticky top-6 max-h-[calc(100vh-3rem)] min-w-0 max-w-2xl flex-1 overflow-y-auto">
          {results}
        </aside>
      ) : (
        <BottomSheet open={sheetOpen} onClose={() => setSheetOpen(false)}>
          {results}
        </BottomSheet>
      )}
    </div>
  )
}
