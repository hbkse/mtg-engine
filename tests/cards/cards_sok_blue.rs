//! Behaviour tests for the blue Saviors of Kamigawa (SOK) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

const ERAYO: OracleId = ERAYO_SORATAMI_ASCENDANT_ERAYOS_ESSENCE;

fn ornithopters(s: &GameState, player: PlayerId, n: usize) -> GameState {
    (0..n).fold(s.clone(), |s, _| {
        cast(&s, player, &ORNITHOPTER, vec![], Payment::default())
    })
}

/// Erayo: the fourth spell of the turn, whoever cast them, flips it; the
/// Essence, a legendary enchantment, counters each opponent's first spell
/// each turn, but not the one that was cast before it was there.
#[test]
fn erayo_flips_with_the_fourth_spell_and_counters_the_first_of_each_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[ERAYO])
        .hand(P0, &[ORNITHOPTER; 4])
        .hand(P1, &[ORNITHOPTER; 2])
        .unknown_library(P1, 3)
        .unknown_library(P0, 3)
        .build();
    let id = s.find_on_battlefield(P0, &ERAYO).unwrap();
    let s = (0..3).fold(s, |s, _| resolve_stack(&ornithopters(&s, P0, 1)));
    assert_eq!(face_name(&s, id), "Erayo, Soratami Ascendant");
    let s = ornithopters(&s, P0, 1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    let c = s.characteristics(id).unwrap();
    assert_eq!(c.name, "Erayo's Essence");
    assert!(!c.is_creature() && c.has_type(CardType::Enchantment));
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert_eq!(s.power(id), None);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_stack(&ornithopters(&s, P1, 1));
    assert!(
        s.find_on_battlefield(P1, &ORNITHOPTER).is_none(),
        "countered"
    );
    let s = ornithopters(&s, P1, 1);
    assert_eq!(s.stack.len(), 1, "only the first");
}

#[test]
fn evermind_has_no_mana_cost_to_pay() {
    let s = Scenario::new()
        .hand(P0, &[EVERMIND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let card = s.find_in_hand(P0, &EVERMIND).unwrap();
    assert!(!queries::can_cast(&s, card, false, None));
    assert!(try_cast(&s, P0, &EVERMIND, vec![], Payment::from_pool()).is_err());
    let c = s.characteristics(card).unwrap();
    assert_eq!((c.colors.clone(), c.mana_value()), (vec![Color::Blue], 0));
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Casts the first exiled card offered, free.
fn cast_free(s: &GameState, targets: Vec<Target>) -> GameState {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected cards to cast, got {:?}", s.pending)
    };
    cast_from(s, P0, cards[0], targets, free()).unwrap()
}

/// Kaho exiles up to three instants, and casts one whose mana value is X.
#[test]
fn kaho_casts_an_exiled_instant_of_mana_value_x() {
    let s = Scenario::new()
        .hand(P0, &[KAHO_MINAMO_HISTORIAN])
        .library(P0, &[MURDER, SHOCK, FOREST, FOREST])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&resolve_top(&go(&s, P0, &KAHO_MINAMO_HISTORIAN, vec![])));
    let lib = |c| find_in_library(&s, P0, c).unwrap();
    let s = choose(&s, P0, vec![lib(&MURDER), lib(&SHOCK)]);
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    let kaho = on(&s, P0, &KAHO_MINAMO_HISTORIAN);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let i = ability_index(&s, kaho, "with mana value X");
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 1);
    let none = activate_x(&s, P0, kaho, i, vec![], Payment::default(), 0).unwrap();
    assert!(
        resolve_top(&none).pending.is_none(),
        "nothing of mana value 0"
    );
    let s = activate_x(&s, P0, kaho, i, vec![], Payment::from_pool(), 1).unwrap();
    let s = cast_free(&resolve_top(&s), vec![Target::Player(P1)]);
    assert_eq!(resolve_stack(&s).player(P1).life, 18);
}
