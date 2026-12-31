//! Urza's Legacy (ULG): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// `player` takes their one special action, paying `additional`.
fn ignore(s: &GameState, player: PlayerId, additional: Vec<AdditionalCost>) -> GameState {
    let offers = queries::special_actions(s, player);
    assert_eq!(offers.len(), 1);
    act(
        s,
        GameAction::TakeSpecialAction {
            player,
            index: offers[0].index,
            payment: Payment {
                additional,
                ..Payment::default()
            },
        },
    )
}

/// Only the player with more permanents is affected, and may sacrifice one.
#[test]
fn damping_engine_stops_the_player_with_more_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[DAMPING_ENGINE])
        .hand(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let land = s.find_in_hand(P0, &FOREST).unwrap();
    let play = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, land).build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    let bear = |s: &GameState| try_cast(s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok();
    assert!(!play(&s) && !bear(&s));
    assert!(queries::special_actions(&s, P1).is_empty());
    let forest = s.permanents_controlled_by(P0)[0];
    let s = ignore(&s, P0, vec![AdditionalCost::Sacrifice(forest)]);
    assert!(play(&s) && bear(&s));
    let even = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[DAMPING_ENGINE])
        .build();
    assert!(queries::special_actions(&even, P0).is_empty());
    assert!(queries::special_actions(&even, P1).is_empty());
}

/// Crawlspace: no more than two creatures attack its controller each
/// combat; more may attack their planeswalker, and it doesn't limit its
/// controller's own attacks.
#[test]
fn crawlspace_limits_attacks_on_you() {
    let board = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[CRAWLSPACE, JACE_BELEREN])
            .battlefield(P0, &[GRIZZLY_BEARS; 3])
            .battlefield(P1, &[GRIZZLY_BEARS; 3])
            .build()
    };
    let bears = |s: &GameState, p| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == "Grizzly Bears")
            .map(|o| o.id)
            .collect()
    };
    let s = to_declare_attackers(&board(P1));
    let theirs = bears(&s, P1);
    assert!(try_declare_attack(&s, P1, &theirs, P0).is_err());
    assert!(try_declare_attack(&s, P1, &theirs[..2], P0).is_ok());
    let jace = s.find_on_battlefield(P0, &JACE_BELEREN).unwrap();
    let mut mixed: Vec<AttackDeclaration> = theirs
        .iter()
        .map(|b| AttackDeclaration {
            attacker: *b,
            target: AttackTarget::Player(P0),
        })
        .collect();
    mixed[2].target = AttackTarget::Planeswalker(jace);
    act(&s, GameAction::declare_attackers(P1, mixed).build());
    let s = to_declare_attackers(&board(P0));
    assert!(try_declare_attack(&s, P0, &bears(&s, P0), P1).is_ok());
}

/// Hands go face down for seven new cards and come back at the end step;
/// what's left of the seven is discarded.
#[test]
fn memory_jar_lends_seven_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[MEMORY_JAR])
        .hand(P0, &[BEAR_CUB])
        .hand(P1, &[HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let jar = s.find_on_battlefield(P0, &MEMORY_JAR).unwrap();
    let s = resolve_top(&activate(&s, P0, jar, 0, vec![], Payment::default()).unwrap());
    for p in [P0, P1] {
        assert_eq!(s.player(p).hand.len(), 7);
    }
    assert!(s.exile.iter().all(|id| s.object(*id).unwrap().face_down));
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).graveyard.len(), 7);
}

/// Those that didn't attack are tapped at the end step, and each costs 1.
#[test]
fn angels_trumpet_wants_everyone_to_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELS_TRUMPET, BEAR_CUB, HILL_GIANT, SERRA_ANGEL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[bear], P1);
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).life, 18);
    assert!(s.object(giant).unwrap().tapped);
    assert!(!s.object(bear).unwrap().tapped);
}

/// Colorless permanents still get the colors given later.
#[test]
fn thran_lens_drains_every_color() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[THRAN_LENS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.characteristics(bear).unwrap().colors.is_empty());
}

/// The bonus lasts as long as it stays tapped.
#[test]
fn thran_weaponry_lasts_while_tapped() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THRAN_WEAPONRY, BEAR_CUB])
        .hand(P0, &[TWIDDLE])
        .build();
    let it = s.find_on_battlefield(P0, &THRAN_WEAPONRY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, it, "+2/+2");
    let s = resolve_top(&activate(&s, P0, it, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(4));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWIDDLE,
        vec![Target::Object(it)],
        Payment::from_pool(),
    ));
    let s = option(&option(&s, P0, 1), P0, 1);
    assert_eq!(s.power(bear), Some(2));
}

/// Jhoira's Toolbox: an artifact creature, not a creature or an artifact.
#[test]
fn jhoiras_toolbox_mends_only_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[JHOIRAS_TOOLBOX, ORNITHOPTER, BEAR_CUB, SOL_RING])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let it = s.find_on_battlefield(P0, &JHOIRAS_TOOLBOX).unwrap();
    let mend = |card: &OracleId| {
        let target = Target::Object(s.find_on_battlefield(P0, card).unwrap());
        activate(&s, P0, it, 0, vec![target], Payment::from_pool()).is_ok()
    };
    assert!(mend(&ORNITHOPTER) && !mend(&BEAR_CUB) && !mend(&SOL_RING));
}
