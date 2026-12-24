//! Plays a short scripted game through the public interface and prints the
//! engine's log. `cargo run --example demo`
//!
//! Everything is a value: a `GameState` goes in, a new `GameState` comes out.
//! Each step below is a pure function `GameState -> GameState`.

use mtg_engine::cards::ids::*;
use mtg_engine::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn act(s: &GameState, action: GameAction) -> GameState {
    apply(s, action, &ApplyFlags::NONE).unwrap_or_else(|e| panic!("{e}"))
}

/// Passes priority (declining any attack/block decision) until `done`.
fn pass_until(s: GameState, done: impl Fn(&GameState) -> bool) -> GameState {
    if done(&s) {
        return s;
    }
    let action = match s.pending.clone() {
        Some(Decision::DeclareAttackers { player }) => {
            GameAction::declare_attackers(player, vec![]).build()
        }
        Some(Decision::DeclareBlockers { player, .. }) => {
            GameAction::declare_blockers(player, vec![]).build()
        }
        Some(d) => panic!("unexpected decision {d:?}"),
        None => GameAction::PassPriority {
            player: s.priority.expect("someone has priority"),
        },
    };
    pass_until(act(&s, action), done)
}

fn main_phase(turn: u32) -> impl Fn(&GameState) -> bool {
    move |s| s.turn.number == turn && s.turn.step == Step::PrecombatMain
}

fn play_land(s: &GameState, player: PlayerId, land: &OracleId) -> GameState {
    let card = s.find_in_hand(player, land).unwrap();
    act(s, GameAction::play_land(player, card).build())
}

fn tap_for_mana(s: &GameState, player: PlayerId, land: &OracleId) -> GameState {
    let source = s
        .permanents()
        .find(|o| o.controller == player && o.card.oracle_id.as_ref() == Some(land) && !o.tapped)
        .unwrap()
        .id;
    act(s, GameAction::activate(player, source, 0).build())
}

fn cast(s: &GameState, player: PlayerId, spell: &OracleId, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand(player, spell).unwrap();
    act(s, GameAction::cast(player, card).targets(targets).build())
}

fn main() {
    let green = cards::deck(&[
        FOREST,
        LLANOWAR_ELVES,
        FOREST,
        BEAR_CUB,
        GIANT_GROWTH,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
        FOREST,
    ])
    .unwrap();
    let white = cards::deck(&[
        PLAINS,
        SAVANNAH_LIONS,
        PLAINS,
        PLAINS,
        PLAINS,
        PLAINS,
        PLAINS,
        PLAINS,
        PLAINS,
        PLAINS,
    ])
    .unwrap();
    let config = GameConfig {
        shuffle: false,
        mulligans: false,
        starting_player: Some(P0),
        ..GameConfig::two_player(green, white)
    };
    let s0 = GameState::new(config).unwrap();

    // Turn 1: Forest, Llanowar Elves.
    let s = pass_until(s0, main_phase(1));
    let s = play_land(&s, P0, &FOREST);
    let s = tap_for_mana(&s, P0, &FOREST);
    let s = cast(&s, P0, &LLANOWAR_ELVES, vec![]);
    let s = pass_until(s, |s| s.stack.is_empty());

    // Turn 2: the opponent plays Savannah Lions.
    let s = pass_until(s, main_phase(2));
    let s = play_land(&s, P1, &PLAINS);
    let s = tap_for_mana(&s, P1, &PLAINS);
    let s = cast(&s, P1, &SAVANNAH_LIONS, vec![]);
    let s = pass_until(s, |s| s.stack.is_empty());

    // Turn 3: Forest, then attack with the (no longer summoning-sick) elves;
    // the lions block, and Giant Growth wins the fight.
    let s = pass_until(s, main_phase(3));
    let s = play_land(&s, P0, &FOREST);
    let s = pass_until(s, |s| {
        s.pending == Some(Decision::DeclareAttackers { player: P0 })
    });
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: elves,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
    );
    let s = pass_until(s, |s| s.pending == Some(Decision::declare_blockers(P1)));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: lions,
                attacker: elves,
            }],
        )
        .build(),
    );
    let s = tap_for_mana(&s, P0, &FOREST);
    let s = cast(&s, P0, &GIANT_GROWTH, vec![Target::Object(elves)]);
    let s = pass_until(s, |s| s.turn.step == Step::PostcombatMain);

    for line in &s.log {
        println!("{line}");
    }
    println!(
        "\nlife: {} = {}, {} = {}",
        s.player(P0).name,
        s.player(P0).life,
        s.player(P1).name,
        s.player(P1).life
    );
    let graveyard: Vec<&str> = s
        .player(P1)
        .graveyard
        .iter()
        .map(|id| s.object(*id).unwrap().name())
        .collect();
    println!("P1 graveyard: {graveyard:?}");
}
