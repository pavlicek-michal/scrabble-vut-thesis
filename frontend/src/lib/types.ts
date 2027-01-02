// Shapes of the data sent by the backend (backend/src/view.rs, games.rs, game.rs).

/** Only players from the time when an account wasn't needed have no email. */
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
} & (
	| ({ type: 'play' } & Play)
	| { type: 'exchange'; count: number; letters?: string }
	| { type: 'pass' | 'resign' }
);

/** `nickname` is null for the computer. */
export type Side = { nickname: string | null; score: number };

export type GameResult = {
	outcome: 'won' | 'lost' | 'draw';
	reason: 'finished' | 'scoreless' | 'resigned' | 'abandoned';
};

export type Game = {
	id: string;
	/** Strength of the computer, null in a game of two people. */
	difficulty: Difficulty | null;
	/** A game of friends without a time limit. */
	untimed: boolean;
	/** Games of a league follow one another by themselves. */
	league: { id: string; name: string } | null;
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

export type Invitation = {
	/** Nickname of the person who sent it. */
	from: string;
	mine: boolean;
	accepted: boolean;
	/** Only for the two players. */
	gameId: string | null;
};

export type Standing = {
	nickname: string;
	me: boolean;
	won: number;
	drawn: number;
	lost: number;
	/** Points in an average game. */
	average: number;
};

/** A game as everybody in the league sees it. */
export type Match = {
	/** Only for the two players. */
	id: string | null;
	/** `active` is the one on turn, or the winner. */
	players: [MatchSide, MatchSide];
};
type MatchSide = { nickname: string; me: boolean; score: number; active: boolean };

export type League = {
	id: string;
	name: string;
	/** Others see only the names of the players. */
	member: boolean;
	/** The best first. */
	players: Standing[];
	running: Match[];
	/** The newest first. */
	finished: Match[];
};

export type Action =
	| { type: 'play'; tiles: PlacedTile[] }
	| { type: 'exchange'; letters: string }
	| { type: 'pass' }
	| { type: 'resign' };

/** The best moves in a position, found at an earlier visit. */
export type SavedAnalysis = { position: number; deep: boolean; candidates: Candidate[] };

/** A move suggested by the analysis. */
export type Candidate = (
	| ({ type: 'play' } & Play)
	| { type: 'exchange'; count: number; letters: string }
	| { type: 'pass' }
) & {
	/** In points. */
	value: number;
	/** Chance to win from 0 to 1. */
	chance: number | null;
	/** Standard error of the difference from the best value, in points. */
	error: number;
	/**
	 * How the value was found: points and the price of the letters that stay, random continuations,
	 * the best play till the end of the game, or the same without enough time to finish.
	 */
	method: 'static' | 'simulation' | 'exact' | 'search';
	/** Letters that stay on the rack. */
	leave: string;
	/** The move that was really played. */
	played: boolean;
};

/** `available` says whether the server can send e-mails at all. */
export type MailSettings = { available: boolean; enabled: boolean };

/** From the weakest: 3, 4, 0, 1, 2. */
export type Difficulty = 0 | 1 | 2 | 3 | 4;
