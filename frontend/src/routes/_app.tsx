import { useEffect, useId, useRef, useState } from 'react'
import { createFileRoute, Link, linkOptions, Outlet } from '@tanstack/react-router'
import logo from '../assets/logo.png'
import { useQuery } from '@tanstack/react-query'
import { LoginPrompt } from '../components/LoginPrompt'
import { currentUserQueryOptions } from '../lib/api'

export const Route = createFileRoute('/_app')({
  component: AppLayout,
})

const navLinks = linkOptions([
  { to: '/election-2026', label: 'Election 2026' },
  { to: '/catfishing/{-$gameNumber}', params: { gameNumber: undefined }, label: 'Catfishing' },
])

function AppLayout() {
  const { data: user, isPending } = useQuery(currentUserQueryOptions)

  return (
    <div className="min-h-screen">
      {user && <Navbar />}
      <main className="mx-auto max-w-7xl p-4">
        {isPending ? null : user ? <Outlet /> : <LoginPrompt />}
      </main>
    </div>
  )
}

// Placeholder nav: swap in real links and the user/balance once those pages exist.
function Navbar() {
  const { data: user } = useQuery(currentUserQueryOptions);
  const [open, setOpen] = useState(false)
  const menuId = useId()
  const headerRef = useRef<HTMLElement>(null)
  const buttonRef = useRef<HTMLButtonElement>(null)

  useEffect(() => {
    if (!open) return
    const onPointerDown = (e: PointerEvent) => {
      if (!headerRef.current?.contains(e.target as Node)) setOpen(false)
    }
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return
      setOpen(false)
      buttonRef.current?.focus()
    }
    document.addEventListener('pointerdown', onPointerDown)
    document.addEventListener('keydown', onKeyDown)
    return () => {
      document.removeEventListener('pointerdown', onPointerDown)
      document.removeEventListener('keydown', onKeyDown)
    }
  }, [open])

  return (
    <header ref={headerRef} className="relative border-b border-gray-200">
      <nav>
        <div className="mx-auto flex max-w-7xl items-center gap-3 px-4 py-2 md:gap-6 md:py-4">
          <Link to="/" className="shrink-0" onClick={() => setOpen(false)}>
            <img src={logo} alt="Catshi" className="h-10 md:h-14" />
          </Link>
          {navLinks.map(({ label, ...link }) => (
            <Link
              key={link.to}
              {...link}
              className="hidden text-gray-700 hover:text-black md:block [&.active]:font-semibold [&.active]:text-black"
            >
              {label}
            </Link>
          ))}
          <span className="ml-auto min-w-0 truncate text-gray-500">{user?.name}</span>
          <button
            ref={buttonRef}
            type="button"
            aria-label="Menu"
            aria-expanded={open}
            aria-controls={menuId}
            onClick={() => setOpen(!open)}
            className="-mr-2 flex size-11 shrink-0 cursor-pointer items-center justify-center rounded text-gray-700 hover:bg-gray-100 md:hidden"
          >
            <svg
              aria-hidden="true"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              className="size-6"
            >
              <path d={open ? 'M6 6l12 12M18 6L6 18' : 'M4 6h16M4 12h16M4 18h16'} />
            </svg>
          </button>
        </div>
        <div
          id={menuId}
          className={`absolute inset-x-0 top-full z-30 max-h-[70dvh] overflow-y-auto border-y border-gray-200 bg-white p-2 shadow-lg md:hidden ${open ? '' : 'hidden'}`}
        >
          {navLinks.map(({ label, ...link }) => (
            <Link
              key={link.to}
              {...link}
              onClick={() => setOpen(false)}
              className="block rounded px-3 py-3 text-gray-700 no-underline hover:bg-gray-100 [&.active]:bg-gray-100 [&.active]:font-semibold [&.active]:text-black"
            >
              {label}
            </Link>
          ))}
        </div>
      </nav>
    </header>
  )
}
