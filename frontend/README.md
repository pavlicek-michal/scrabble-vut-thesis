# Slovosled frontend

SvelteKit 3 + Svelte 5 + TypeScript. A single page app (no server-side rendering): `npm run build`
writes static files to `build/`, which the backend serves together with the API.

Use `../dev.sh` for development. It also starts the backend, to which Vite forwards `/api`.

## Structure

```
src/
├── global.css                 # colours (light and dark), buttons, form fields
├── lib/
│   ├── api.ts                 # requests to the backend and Czech texts of its errors
│   ├── connection.svelte.ts       # whether the backend can be reached
│   ├── types.ts               # shapes of the backend's data
│   ├── account.ts             # guests, who play without registration
│   ├── settings.svelte.ts     # theme and sounds, kept in the browser
│   ├── sound.ts, text.ts, toasts.svelte.ts
│   ├── components/            # board, tiles, rack, dialogs; Stage is the layout around a board
│   └── game/
│       ├── rules.ts           # board, letter values, score preview of the laid word
│       ├── rack.ts            # the player's tiles
│       ├── motion.ts          # tiles gliding to their new place
│       ├── review.ts          # how good a played move was
│       └── session.svelte.ts  # a running game: server state + tiles being moved
└── routes/
    ├── (app)/
    │   ├── (signed-in)/           # guests are signed in too
    │   │   ├── hra/[id]/          # a game, against the computer or online
    │   │   ├── analyza-hry/[id]/  # analysis of a finished game
    │   │   ├── seznam-her/        # list of games
    │   │   └── nastaveni/         # theme, sounds, nickname, password
    │   ├── hledani-hry/           # waiting for anybody, or for a friend (?kod=)
    │   ├── prihlaseni/
    │   └── registrace/
    └── odhlasit/
e2e/                           # browser tests
```

The backend decides everything that matters (words, scores, turns). The rules here only show the
score while a word is being laid.

The fonts are Eczar (tiles and headings) and Commissioner, served from npm packages.

## Commands

```bash
npm run check      # types
npm run lint       # formatting and ESLint
npm test           # unit tests
npm run test:e2e   # builds everything and plays in Microsoft Edge (BROWSER_CHANNEL=chrome for Chrome)
npm run format
```
