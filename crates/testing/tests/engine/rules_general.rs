//! General rules (rules 100-102): players act in APNAP order (101.4), or
//! in the order the card sets (101.1); choices several players make in
//! turn before one action on all of them (608.2e), and a number of
//! objects to choose computed as the choice is made (608.2d).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn spell_in_hand(s: &GameState, player: PlayerId, instant: bool, effect: Effect) -> GameState {
    let id = OracleId::new("test-choices-spell");
    let card = if instant {
        CardDefinition::instant(id, "choices", "{0}")
    } else {
        CardDefinition::sorcery(id, "choices", "{0}")
    };
    Scenario::new()
        .card_in_hand(player, card.spell(vec![], effect))
        .add_to(s)
}

fn cast_it(s: &GameState, player: PlayerId) -> GameState {
    let spell = s.find_in_hand_named(player, "choices").unwrap();
    apply(
        s,
        GameAction::cast(player, spell)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap()
}

/// "Each player chooses a creature they control" (joining the choices),
/// then "exile those creatures".
fn each_chooses_then_exile(players: PlayerRef) -> Effect {
    Effect::seq(vec![
        Effect::ForEachPlayer {
            players,
            effect: Box::new(Effect::ChooseObjects {
                chooser: PlayerRef::ThatPlayer,
                filter: ObjectFilter::creature().controlled_by_that_player(),
                count: Amount::Fixed(1),
                add_to_chosen: true,
                per_type: false,
                up_to: false,
                together: vec![],
            }),
        }
        .named("chosen"),
        Effect::exile(Objects::named("chosen")),
    ])
}

/// Rules 608.2e / 101.4: each player chooses in turn, then one action
/// happens to everything chosen.
#[test]
fn each_player_chooses_then_one_action_on_all_of_them() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let s = spell_in_hand(
        &s,
        P0,
        false,
        each_chooses_then_exile(PlayerRef::EachPlayer),
    );
    let s = resolve_top(&cast_it(&s, P0));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P0, .. })
    ));
    let s = choose(&s, P0, vec![s.find_on_battlefield(P0, &BEAR_CUB).unwrap()]);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let s = choose(
        &s,
        P1,
        vec![s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap()],
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(s.exile.len(), 2);
}

/// Rule 101.1: "starting with you, each player ..." sets the order, even
/// on another player's turn (where 101.4 would have the active player
/// first).
#[test]
fn starting_with_you_each_player_chooses() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let s = spell_in_hand(
        &s,
        P0,
        true,
        each_chooses_then_exile(PlayerRef::EachPlayerStartingWithYou),
    );
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast_it(&s, P0));
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { player: P0, .. })),
        "the controller chooses first: {:?}",
        s.pending
    );
}

/// Rule 608.2d: "choose a number of creatures equal to the number of
/// Forests you control": the number is computed as the choice is made.
#[test]
fn a_number_of_objects_to_choose_computed_as_it_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, BEAR_CUB])
        .build();
    let forests = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control().named("Forest")),
        what: Aggregate::Count,
    };
    let effect = Effect::seq(vec![
        Effect::ChooseObjects {
            chooser: PlayerRef::Controller,
            filter: ObjectFilter::creature(),
            count: forests,
            add_to_chosen: false,
            per_type: false,
            up_to: false,
            together: vec![],
        }
        .named("chosen"),
        Effect::exile(Objects::named("chosen")),
    ]);
    let s = resolve_top(&cast_it(&spell_in_hand(&s, P0, false, effect), P0));
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(choose_objects_rejected(&s, vec![bears[0]]), "two of them");
    let s = choose(&s, P0, vec![bears[0], lions]);
    assert_eq!(s.exile.len(), 2);
}

fn choose_objects_rejected(s: &GameState, objects: Vec<ObjectId>) -> bool {
    apply(
        s,
        GameAction::ChooseObjects {
            player: P0,
            objects,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

#[test]
fn each_player_chooses_in_apnap_order() {
    // Rule 101.4: the active player (here player 1) makes their choice
    // first, whoever controls the spell.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, SWAMP, FOREST])
        .hand(P1, &[DEADLY_BREW])
        .build();
    let lands = vec![
        s.find_on_battlefield(P1, &SWAMP).unwrap(),
        s.find_on_battlefield(P1, &FOREST).unwrap(),
    ];
    let s = cast(&s, P1, &DEADLY_BREW, vec![], Payment::tap(&lands));

    let s = resolve_top(&s);

    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { player: P1, .. })),
        "the active player chooses first: {:?}",
        s.pending
    );
}
