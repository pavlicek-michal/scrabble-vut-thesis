//! What a player is allowed to see of a game.

use serde::Serialize;

use crate::db::{GameRecord, LeagueName};
use crate::game::{EndReason, Move, MoveKind, Player, sort_letters};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameView {
    id: String,
    /// Strength of the computer, `None` in a game of two people.
    difficulty: Option<u8>,
    /// A game of friends without a time limit.
    untimed: bool,
    league: Option<LeagueName>,
    created_at: i64,
    your_turn: bool,
    me: Side,
    opponent: Side,
    rack: String,
    /// Sorted letters that the player can't see: the bag and the opponent's rack.
    unseen: String,
    bag_count: usize,
    moves: Vec<MoveView>,
    result: Option<ResultView>,
    /// Only after the game.
    opponent_rack: Option<String>,
    /// Seconds until the player can claim the win because the opponent doesn't play.
    claim_in: Option<i64>,
}

#[derive(Serialize)]
struct Side {
    /// `None` is the computer.
    nickname: Option<String>,
    score: i32,
}

#[derive(Serialize)]
struct MoveView {
    mine: bool,
    /// The opponent's rack is shown only after the game.
    rack: Option<String>,
    #[serde(flatten)]
    kind: MoveKind,
}

#[derive(Serialize)]
struct ResultView {
    outcome: &'static str,
    reason: EndReason,
}

impl GameView {
    pub fn is_over(&self) -> bool {
        self.result.is_some()
    }

    pub fn new(record: GameRecord, me: Player) -> Self {
        let GameRecord {
            game,
            nicknames: [first, second],
            created_at,
            idle,
            league,
        } = record;
        let opponent = 1 - me;
        let claim_in = game.claim_in(me, idle);
        let (my_name, opponent_name) = if me == 0 {
            (first, second)
        } else {
            (second, first)
        };
        let over = game.end.is_some();
        let your_turn = !over && game.turn() == me;
        let [rack1, rack2] = game.racks;
        let (rack, opponent_rack) = if me == 0 {
            (rack1, rack2)
        } else {
            (rack2, rack1)
        };
        let move_view = |mv: Move| MoveView {
            mine: mv.player == me,
            rack: (over || mv.player == me).then_some(mv.rack),
            kind: match mv.kind {
                // what the opponent threw away stays a secret
                MoveKind::Exchange { count, .. } if !over && mv.player != me => {
                    let letters = String::new();
                    MoveKind::Exchange { count, letters }
                }
                kind => kind,
            },
        };
        GameView {
            id: game.id,
            difficulty: game.difficulty,
            untimed: game.untimed,
            league,
            created_at,
            claim_in,
            your_turn,
            me: Side {
                nickname: my_name,
                score: game.scores[me],
            },
            opponent: Side {
                nickname: opponent_name,
                score: game.scores[opponent],
            },
            unseen: sort_letters(&(game.bag.clone() + &opponent_rack)),
            bag_count: game.bag.chars().count(),
            rack,
            opponent_rack: over.then_some(opponent_rack),
            moves: game.moves.into_iter().map(move_view).collect(),
            result: game.end.map(|end| ResultView {
                outcome: match end.winner {
                    None => "draw",
                    Some(winner) if winner == me => "won",
                    Some(_) => "lost",
                },
                reason: end.reason,
            }),
        }
    }
}
