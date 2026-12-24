//! Behaviour tests for the green Saviors of Kamigawa (SOK) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Promised Kannushi: soulshift 7 on a Human Druid: it returns a Spirit
/// with mana value 7 or less, never itself.
#[test]
fn promised_kannushi_returns_a_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[PROMISED_KANNUSHI])
        .graveyard(P0, &[KAMI_OF_LUNACY])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let kannushi = s.find_on_battlefield(P0, &PROMISED_KANNUSHI).unwrap();
    let kami = s.player(P0).graveyard[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(kannushi)],
        Payment::from_pool(),
    ));
    let itself = *s
        .player(P0)
        .graveyard
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Promised Kannushi")
        .unwrap();
    let a = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(itself)],
    };
    assert!(apply(&s, a, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(kami)]));
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

const SASAYA: OracleId = SASAYA_OROCHI_ASCENDANT_SASAYAS_ESSENCE;

fn flipped(lands: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield_flipped(P0, &[SASAYA])
        .battlefield(P0, lands)
        .battlefield(P1, &[FOREST])
        .build()
}

/// "Reveal your hand: If you have seven or more land cards in your hand,
/// flip Sasaya."
#[test]
fn sasaya_flips_with_seven_lands_in_hand() {
    for lands in [6, 7] {
        let s = Scenario::new()
            .battlefield(P0, &[SASAYA])
            .hand(P0, &vec![FOREST; lands])
            .hand(P0, &[GRIZZLY_BEARS])
            .build();
        let id = s.find_on_battlefield(P0, &SASAYA).unwrap();
        let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.object(id).unwrap().flipped, lands == 7);
    }
}

/// Sasaya's Essence: one more mana for each other land you control of the
/// same name: four Forests make {G}{G}{G}{G}; another player's don't count.
#[test]
fn sasayas_essence_adds_for_each_other_land_of_that_name() {
    let s = flipped(&[FOREST, FOREST, FOREST, FOREST, MOUNTAIN]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let tapped = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Green), 4);
    assert!(tapped.stack.is_empty(), "a mana ability (605.4a)");
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let tapped = activate(&s, P0, mountain, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Its ruling: from a land that made {R}{G}, any combination of {R} and
/// {G}: three more for four Mossfire Valleys.
#[test]
fn sasayas_essence_adds_any_combination_of_the_types_produced() {
    // "{T}: Add {R}{G}."
    let id = OracleId::new("test-valley");
    let valley = CardDefinition::land(id.clone(), "Valley").with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Green])),
    ));
    let s = (0..4)
        .fold(
            Scenario::new().battlefield_flipped(P0, &[SASAYA]),
            |s, _| s.permanent(P0, valley.clone()),
        )
        .build();
    let valley = s.find_on_battlefield(P0, &id).unwrap();
    let tap = |mana: Vec<ManaType>| {
        let payment = Payment {
            additional: vec![AdditionalCost::TriggeredManaChoice {
                source: valley,
                mana,
            }],
            ..Payment::from_pool()
        };
        let action = GameAction::activate(P0, valley, 0)
            .payment(payment)
            .mana_choice(ManaType::Green)
            .build();
        let pool = act(&s, action).player(P0).mana_pool.clone();
        (pool.get(ManaType::Red), pool.get(ManaType::Green))
    };
    assert_eq!(tap(vec![ManaType::Red; 3]), (4, 1));
    assert_eq!(
        tap(vec![ManaType::Red, ManaType::Green, ManaType::Red]),
        (3, 2)
    );
    assert_eq!(tap(vec![]), (1, 4), "the land's own choice for the rest");
}

/// Endless Swarm: each upkeep's copy counts the hand as it resolves.
#[test]
fn endless_swarm_counts_the_hand_each_time() {
    let s = Scenario::new()
        .hand(P0, &[ENDLESS_SWARM, FOREST, FOREST])
        .mana(P0, ManaType::Green, 8)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let snakes = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Snake Token")
            .count()
    };
    let s = resolve_top(&cast(&s, P0, &ENDLESS_SWARM, vec![], Payment::from_pool()));
    assert_eq!(snakes(&s), 2);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(snakes(&s), 4);
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Sekki: damage becomes Spirits, one counter each; when the damage can't
/// be prevented the counters still go and the Spirits still come (ruling).
#[test]
fn sekki_turns_damage_into_spirits() {
    let s = Scenario::new()
        .hand(P0, &[SEKKI_SEASONS_GUIDE, SHOCK])
        .mana(P0, ManaType::Green, 8)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&go(&s, P0, &SEKKI_SEASONS_GUIDE, vec![]));
    let sekki = on(&s, P0, &SEKKI_SEASONS_GUIDE);
    assert_eq!(s.power(sekki), Some(8));
    let s = resolve_top(&go(&s, P0, &SHOCK, vec![Target::Object(sekki)]));
    assert_eq!(
        (s.power(sekki), s.object(sekki).unwrap().damage),
        (Some(6), 0)
    );
    assert_eq!(s.battlefield.len(), 3);
}
