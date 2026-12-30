// Shapes of the data sent by the backend (backend/src/view.rs, games.rs, game.rs).

/** Guests have no email. */
export type User = { id: string; nickname: string; email: string | null };

export type Direction = 'horizontal' | 'vertical';

export type PlacedTile = {
	row: number;
	col: number;
	/** Uppercase; for a joker the letter it stands for. */
	letter: string;
	joker: boolean;
};

export type Play = {
	/** "(A)" was already on the board, a lowercase letter is a joker. */
	word: string;
	row: number;
	col: number;
	direction: Direction;
	points: number;
	tiles: PlacedTile[];
};

export type Move = {
	mine: boolean;
	/** The rack before the move. Hidden for the opponent's moves until the game ends. */
	rack: string | null;
} & (({ type: 'play' } & Play) | { type: 'exchange'; count: number } | { type: 'pass' | 'resign' });

/** `nickname` is null for the computer. */
export type Side = { nickname: string | null; score: number };

export type GameResult = {
	outcome: 'won' | 'lost' | 'draw';
	reason: 'finished' | 'scoreless' | 'resigned' | 'abandoned';
};

export type Game = {
	id: string;
	/** Strength of the computer, null in a game of two people. */
	difficulty: 0 | 1 | 2 | null;
	createdAt: number;
	yourTurn: boolean;
	me: Side;
	opponent: Side;
	rack: string;
	/** Letters in the bag and on the opponent's rack. */
	unseen: string;
	bagCount: number;
	moves: Move[];
	result: GameResult | null;
	/** Only after the game. */
	opponentRack: string | null;
	/** Seconds until the win can be claimed because the opponent doesn't play. */
	claimIn: number | null;
};

export type Action =
	| { type: 'play'; tiles: PlacedTile[] }
	| { type: 'exchange'; letters: string }
	| { type: 'pass' }
	| { type: 'resign' };

/** A move suggested by the analysis. */
export type Candidate = Omit<Play, 'points'> & {
	score: number;
	value: number;
	method: 'static' | 'monteCarlo' | 'alphaBeta';
	leave: string;
};
