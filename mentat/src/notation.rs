/*
 * Mentat - A Scrabble AI
 * Created as a part of Bachelor's thesis at VUT Brno
 * Author: Michal Pavlíček xpavlim00
 * Description: Unfinished file containing the code for reading and parsing the game notation files.
 */

use crate::board;
use std::collections::LinkedList;
use std::fs;

/* Enum for every type of Scrabble move */
#[derive(Debug)]
enum MoveType {
    Exchange,
    Pass,
    Play,
    Challenge,
    Resign,
    EndGame,
}

/* Struct for move written in the official Scrabble notation */
#[derive(Debug)]
pub struct PlayerTurn {
    player: String,
    pub board_move: Option<board::WordPlacement>,
    points: u8,
    rack_state: String,
    move_type: MoveType,
    note: String,
}

/* Metadata for game information */
enum Metadata {
    CharacterEncoding(String),
    Description(String),
    ID(String),
    Lexicon(String),
    Note(String),
}

/*
 * Struct for the whole game, containing all moves and metadata
 * The moves are stored in a linked list, so that we can easily add and remove moves
 * The metadata is also stored in a linked list, so that we can easily add and remove metadata
 */
pub struct AnnotatedGame {
    title: String,
    player1: String,
    player2: String,
    moves: LinkedList<PlayerTurn>,
    metadata: LinkedList<Metadata>,
}

/**
 * AnnotatedGame implementation
 */
impl AnnotatedGame {
    pub fn new() -> AnnotatedGame {
        AnnotatedGame {
            title: String::new(),
            player1: String::new(),
            player2: String::new(),
            moves: LinkedList::new(),
            metadata: LinkedList::new(),
        }
    }

    pub fn get_moves(&self) -> &LinkedList<PlayerTurn> {
        &self.moves
    }

    // print
    pub fn print(&self) {
        println!("Title: {}", self.title);
        println!("Player1: {}", self.player1);
        println!("Player2: {}", self.player2);

        for m in &self.metadata {
            match m {
                Metadata::CharacterEncoding(s) => println!("Character Encoding: {}", s),
                Metadata::Description(s) => println!("Description: {}", s),
                Metadata::ID(s) => println!("ID: {}", s),
                Metadata::Lexicon(s) => println!("Lexicon: {}", s),
                Metadata::Note(s) => println!("Note: {}", s),
            }
        }

        let mut index: u8 = 1;
        for m in &self.moves {
            print!("{}. ", index);
            match m.move_type {
                MoveType::Exchange => println!("{} exchanged", m.player),
                MoveType::Pass => println!("{} passed", m.player),
                MoveType::Play => match &m.board_move {
                    Some(board::WordPlacement::HorizontalPlacement((row, col), word)) => {
                        println!(
                            "{} played {} at {}{} for {} points",
                            m.player, word, row, col, m.points
                        )
                    }
                    Some(board::WordPlacement::VerticalPlacement((row, col), word)) => {
                        println!(
                            "{} played {} at {}{} for {} points",
                            m.player, word, row, col, m.points
                        )
                    }
                    None => println!("{} played something", m.player),
                },
                MoveType::Challenge => println!("{} challenged", m.player),
                MoveType::Resign => println!("{} resigned", m.player),
                MoveType::EndGame => println!("{} ended the game", m.player),
            }
            index += 1;
        }
    }
}

/**
 * Loads the game from a file and parses it into the AnnotatedGame struct
 */
pub fn load_game_from_file(file: &str) -> AnnotatedGame {
    let mut notation = AnnotatedGame::new();

    // read file
    let contents = fs::read_to_string(file).expect("Something went wrong reading the file");

    println!("------- Extracting ----------");
    parse_game_data(contents, &mut notation);

    notation
}

// FSM
/**
 * Converts the notation to a move on the board
 * The notation is in the form of "A1" or "12A" or "A12"
 * The first letter is the row, the second letter is the column
 */
fn convert_notation_to_move(coords: &str, word: &str) -> Option<board::WordPlacement> {
    let count = coords.chars().count();
    if count < 2 || count > 3 {
        return None;
    }

    let mut chars = coords.chars();

    if count == 2 {
        println!("{:#?}", chars);
        let x = chars.next().unwrap();
        let y = chars.next().unwrap();
        if x.is_alphabetic() && y.is_numeric() {
            return Some(board::WordPlacement::VerticalPlacement(
                (x, y as usize - '0' as usize - 1),
                word.to_string(),
            ));
        } else if x.is_numeric() && y.is_alphabetic() {
            return Some(board::WordPlacement::HorizontalPlacement(
                (x as usize - '0' as usize - 1, y),
                word.to_string(),
            ));
        }
    } else if count == 3 {
        let x = chars.next().unwrap();
        let y = chars.next().unwrap();
        let z = chars.next().unwrap();

        if x.is_numeric() && y.is_numeric() && z.is_alphabetic() {
            // e.g., "12A" - vertical play with two-digit number
            let tens = x.to_digit(10)? as usize * 10;
            let ones = y.to_digit(10)? as usize;
            let pos = tens + ones - 1;
            return Some(board::WordPlacement::HorizontalPlacement(
                (pos, z),
                word.to_string(),
            ));
        } else if x.is_alphabetic() && y.is_numeric() && z.is_numeric() {
            // e.g., "A12" - horizontal play with two-digit number
            let tens = y.to_digit(10)? as usize * 10;
            let ones = z.to_digit(10)? as usize;
            let pos = tens + ones - 1;
            return Some(board::WordPlacement::VerticalPlacement(
                (x, pos),
                word.to_string(),
            ));
        }
    }

    None
}

/**
 * Parses the game data from the file and fills the AnnotatedGame struct
 * The function is called from load_game_from_file
 */
fn parse_game_data(contents: String, notation: &mut AnnotatedGame) {
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        match trimmed.chars().next() {
            Some('#') => {
                let rest = &trimmed[1..].trim();
                println!("#: {}", rest);

                if rest.starts_with('c') {
                    notation
                        .metadata
                        .push_back(Metadata::CharacterEncoding(rest.to_string()));
                } else if rest.starts_with('d') {
                    notation
                        .metadata
                        .push_back(Metadata::Description(rest.to_string()));
                } else if rest.starts_with('i') {
                    notation.metadata.push_back(Metadata::ID(rest.to_string()));
                } else if rest.starts_with('l') {
                    notation
                        .metadata
                        .push_back(Metadata::Lexicon(rest.to_string()));
                } else if rest.starts_with('n') {
                    notation
                        .metadata
                        .push_back(Metadata::Note(rest.to_string()));
                } else if rest.starts_with('p') {
                    if notation.player1.is_empty() {
                        notation.player1 = rest.to_string();
                    } else {
                        notation.player2 = rest.to_string();
                    }
                }
            }
            Some('>') => {
                let parts = trimmed.split_whitespace().collect::<Vec<&str>>();
                let len_parts = parts.len();

                let mut name: &str = "";
                let mut rack: &str = "";
                let mut coords: &str = "";
                let mut word: &str = "";
                let mut points_gained: &str = "";
                let mut points_cumulative: &str = "";

                name = parts[0];
                // remove first and last char
                name = &name[1..name.len() - 1];
                if len_parts == 6 {
                    rack = parts[1];
                    coords = parts[2];
                    word = parts[3];
                    points_gained = parts[4];
                    // remove + from points_gained and convert to u8
                    points_gained = &points_gained[1..];
                    let points_gained: u8 = points_gained.parse().unwrap();
                    points_cumulative = parts[5];
                    println!(
                        "Move by {}: played {} at {} for {} points",
                        name, word, coords, points_gained
                    );
                    notation.moves.push_back(PlayerTurn {
                        player: name.to_string(),
                        board_move: convert_notation_to_move(coords, word),
                        points: points_gained,
                        rack_state: rack.to_string(),
                        move_type: MoveType::Play,
                        note: String::new(),
                    });
                } else if len_parts == 5 {
                    rack = parts[1];
                    _ = parts[2];
                    points_gained = parts[3];
                    points_cumulative = parts[4];
                    if points_gained == "+0" {
                        println!("PASS by {}", name);
                        notation.moves.push_back(PlayerTurn {
                            player: name.to_string(),
                            board_move: None,
                            points: 0,
                            rack_state: rack.to_string(),
                            move_type: MoveType::Pass, // Or exchange???
                            note: String::new(),
                        });
                    } else if points_gained.starts_with("-") {
                        println!("CHALLENGE by {}", name);
                        notation.moves.push_back(PlayerTurn {
                            player: name.to_string(),
                            board_move: None,
                            points: 0,
                            rack_state: rack.to_string(),
                            move_type: MoveType::Challenge,
                            note: String::new(),
                        });
                    }
                } else if len_parts == 4 {
                    rack = parts[1];
                    points_gained = parts[2];
                    points_cumulative = parts[3];
                    println!("ENDGAME by {}", name);
                    notation.moves.push_back(PlayerTurn {
                        player: name.to_string(),
                        board_move: None,
                        points: 0,
                        rack_state: rack.to_string(),
                        move_type: MoveType::EndGame,
                        note: String::new(),
                    });
                } else {
                    println!("Unknown: {}", trimmed);
                }
            }
            Some(_) => {
                let rest = &trimmed.trim();
                println!("Unknown: {}", rest);
            }
            None => continue,
        }
    }
}
