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
│   ├── account.ts             # the way to signing in and back
│   ├── install.svelte.ts      # installing the app, notifications.svelte.ts, invitation.ts
│   ├── settings.svelte.ts     # theme and sounds, kept in the browser
│   ├── sound.ts, text.ts, toasts.svelte.ts
│   ├── components/            # board, tiles, rack, dialogs; Stage is the layout around a board
│   └── game/
│       ├── rules.ts           # board, letter values, score preview of the laid word
│       ├── rack.ts            # the player's tiles
│       ├── motion.ts          # tiles gliding to their new place
│       ├── review.ts          # how good a played move was
│       └── session.svelte.ts  # a running game: server state + tiles being moved
├── service-worker/            # shows notifications when the app is closed
└── routes/
    ├── (app)/
    │   ├── (signed-in)/           # everything that needs an account
    │   │   ├── hra/[id]/          # a game, against the computer or online
    │   │   ├── analyza-hry/[id]/  # analysis of a finished game
    │   │   ├── hledani-hry/       # waiting for anybody
    │   │   ├── seznam-her/        # list of games
    │   │   └── nastaveni/         # theme, sounds, nickname, password
    │   ├── pozvanka/[kod]/        # an invitation: installation, account, notifications, game
    │   ├── bez-emailu/            # turns e-mails off from a link in them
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
                   # and in WebKit, the browser of iPhones (npx playwright install webkit)
npm run format
```
