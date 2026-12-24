//! Behaviour tests for the land Ice Age (ICE) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Halls of Mist: a creature that attacked during its controller's last
/// turn can't attack; the turn after, it can again. A creature that stayed
/// home can.
#[test]
fn halls_of_mist_rests_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[HALLS_OF_MIST, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[FOREST; 6])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    let next_attack = |s: &GameState, turn: u32, age: usize| {
        let s = advance_until(s, |s| {
            s.turn.number == turn && matches!(s.pending, Some(Decision::EffectChoice { .. }))
        });
        let s = pay(&s, P0, Some(Payment::tap(&forests[..age])));
        advance_until(&s, |s| {
            s.turn.number == turn && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let s = next_attack(&s, 3, 1);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
    let s = attack(&s, P0, &[giant], P1);
    let s = next_attack(&s, 5, 2);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_ok());
    assert!(try_declare_attack(&s, P0, &[giant], P1).is_err());
}

/// Halls of Mist: "its controller's last turn" is that of whoever controls
/// the creature now: having attacked on its old controller's turn doesn't
/// count.
#[test]
fn halls_of_mist_after_a_change_of_control() {
    let take = CardDefinition::instant(OracleId::new("test-take"), "Take", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P1, take)
        .battlefield(P1, &[HALLS_OF_MIST, FOREST])
        .battlefield(P0, &[RAGING_GOBLIN])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let goblin = s.find_on_battlefield(P0, &RAGING_GOBLIN).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[goblin], P1);
    let take = s.find_in_hand_named(P1, "Take").unwrap();
    let s = act(&s, GameAction::pass(P0));
    let to = vec![Target::Object(goblin)];
    let s = resolve_top(&cast_from(&s, P1, take, to, Payment::from_pool()).unwrap());
    assert_eq!(s.object(goblin).unwrap().controller, P1);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    let s = pay(&s, P1, Some(Payment::tap(&[forest])));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[goblin], P0).is_ok());
}

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
}

/// Glacial Chasm: a land as it enters (itself, alone), no attacks, no
/// damage to you, and 2 more life each upkeep.
#[test]
fn glacial_chasm_keeps_you_safe_at_a_price() {
    let s = Scenario::new()
        .hand(P0, &[GLACIAL_CHASM])
        .battlefield(P0, &[FOREST, HILL_GIANT])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&play_land(&s, P0, &GLACIAL_CHASM));
    let s = choose(&s, P0, vec![on(&s, P0, &FOREST)]);
    on(&s, P0, &GLACIAL_CHASM);
    let s = act(&s, GameAction::pass(P0));
    let at = vec![Target::Player(P0)];
    let s = resolve_top(&cast(&s, P1, &SHOCK, at, Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 3 && !s.stack.is_empty()
    }));
    let gone = pay(&s, P0, None);
    assert!(gone.find_on_battlefield(P0, &GLACIAL_CHASM).is_none());
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!(s.player(P0).life, 18);
    let giant = on(&s, P0, &HILL_GIANT);
    assert!(try_declare_attack(&to_declare_attackers(&s), P0, &[giant], P1).is_err());

    let s = Scenario::new().hand(P0, &[GLACIAL_CHASM]).build();
    let mut s = resolve_top(&play_land(&s, P0, &GLACIAL_CHASM));
    if s.pending.is_some() {
        s = choose(&s, P0, vec![on(&s, P0, &GLACIAL_CHASM)]);
    }
    assert!(s.battlefield.is_empty());
}

/// The depletion lands: tapped for mana, they stay tapped a turn.
#[test]
fn a_depletion_land_rests_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[RIVER_DELTA])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let delta = on(&s, P0, &RIVER_DELTA);
    let i = s
        .abilities_of(delta)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate_for_mana(&s, P0, delta, i, Payment::default(), ManaType::Black).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
    let depletion = CounterKind::Named("depletion".into());
    let counters = |s: &GameState| s.object(delta).unwrap().counters.get(&depletion).copied();
    assert_eq!(counters(&s), Some(1));
    let main = |s: &GameState, turn| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain
        })
    };
    let s = main(&s, 3);
    assert!(s.object(delta).unwrap().tapped && counters(&s).is_none());
    assert!(!main(&s, 5).object(delta).unwrap().tapped);
}
