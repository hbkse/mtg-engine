//! Behaviour tests for the white Torment (TOR) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Equal Treatment: 1 damage becomes 2 and so does 3, to players and
/// permanents, whoever's source; one effect applies once to each event, so
/// a doubling before or after it is the affected player's to order.
#[test]
fn equal_treatment_sets_damage_to_two() {
    let s = Scenario::new()
        .battlefield(P0, &[PRODIGAL_PYROMANCER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[EQUAL_TREATMENT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EQUAL_TREATMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2, "a card drawn");
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let pinger = s.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(giant).unwrap().damage, 2);
    let i = ability_index(&s, pinger, "damage");
    let to = vec![Target::Player(P1)];
    let s = resolve_top(&activate(&s, P0, pinger, i, to, Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 18);
}

/// Equal Treatment lasts this turn, and changes each source's damage to
/// each recipient, combat damage too.
#[test]
fn equal_treatment_in_combat_and_after() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[EQUAL_TREATMENT])
        .battlefield(P0, &[PLAINS, PLAINS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let plains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Plains")
        .map(|o| o.id)
        .collect();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EQUAL_TREATMENT,
        vec![],
        Payment::tap(&plains),
    ));
    let s = attack(&to_declare_attackers(&s), P0, &[giant, lions], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.continuous_effects.is_empty());
}

/// Cleansing Meditation: at threshold, your destroyed enchantment cards come
/// back; an Aura finds nothing that came back with it.
#[test]
fn cleansing_meditation_returns_yours_at_threshold() {
    for (cards, back) in [(6, false), (7, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[COMPULSION])
            .battlefield(P1, &[TEST_OF_ENDURANCE])
            .graveyard(P0, &vec![FOREST; cards])
            .hand(P0, &[CLEANSING_MEDITATION])
            .mana(P0, ManaType::White, 3)
            .build();
        let s = cast(&s, P0, &CLEANSING_MEDITATION, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        assert_eq!(s.find_on_battlefield(P0, &COMPULSION).is_some(), back);
        assert!(s.find_in_graveyard(P1, &TEST_OF_ENDURANCE).is_some());
    }
}

/// Floating Shield: the sacrifice's protection is from the color chosen as
/// it entered.
#[test]
fn floating_shield_keeps_its_color_when_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[FLOATING_SHIELD, SHOCK])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = Target::Object(bears);
    let giant = Target::Object(giant);
    let s = cast(&s, P0, &FLOATING_SHIELD, vec![bears], Payment::from_pool());
    let s = option(&resolve_top(&s), P0, 3);
    let aura = s.find_on_battlefield(P0, &FLOATING_SHIELD).unwrap();
    let shock = |s: &GameState, t| try_cast(s, P0, &SHOCK, vec![t], Payment::from_pool()).is_ok();
    assert!(!shock(&s, bears) && shock(&s, giant));
    let i = ability_index(&s, aura, "Sacrifice this Aura");
    let s = activate(&s, P0, aura, i, vec![giant], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert!(shock(&s, bears) && !shock(&s, giant));
}

/// Spirit Flare: the damage only if the creature was tapped by it; flashback
/// costs 3 life too.
#[test]
fn spirit_flare_taps_for_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
        .graveyard(P0, &[SPIRIT_FLARE])
        .battlefield(P0, &[PLAINS, PLAINS])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let flare = s.find_in_graveyard(P0, &SPIRIT_FLARE).unwrap();
    let lands = s.objects_matching(
        &ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
        P0,
        None,
    );
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::tap(&lands)
    };
    let targets = vec![Target::Object(giant), Target::Object(bears)];
    let s = resolve_top(&cast_from(&s, P0, flare, targets, flashback).unwrap());
    assert_eq!(s.player(P0).life, 17);
    assert!(s.object(giant).unwrap().tapped);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Transcendence: life below 1 doesn't lose, life lost is gained back twice,
/// 20 life loses.
#[test]
fn transcendence_turns_life_upside_down() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSCENDENCE])
        .life(P0, 2)
        .hand(P0, &[LIGHTNING_BOLT, LIFE_BURST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, -1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 5);
    let s = Scenario::new()
        .battlefield(P0, &[TRANSCENDENCE])
        .life(P0, 20)
        .build();
    let s = act(&s, GameAction::pass(P0));
    assert!(!resolve_stack(&s).player(P0).in_game());
}

/// Vengeful Dreams: X cards discarded, X attackers exiled.
#[test]
fn vengeful_dreams_exiles_an_attacker_for_each_card() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::BeginningOfCombat)
        .battlefield(P1, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[VENGEFUL_DREAMS, SHOCK, OPT])
        .build();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &VENGEFUL_DREAMS).unwrap();
    let hand = [
        s.find_in_hand(P0, &SHOCK).unwrap(),
        s.find_in_hand(P0, &OPT).unwrap(),
    ];
    let lands = s.objects_matching(
        &ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
        P0,
        None,
    );
    let s = attack(&to_declare_attackers(&s), P1, &[air, bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let go = |discards: usize| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .targets(vec![Target::Object(air), Target::Object(bears)])
                .payment(Payment {
                    additional: hand[..discards]
                        .iter()
                        .map(|c| AdditionalCost::Discard(*c))
                        .collect(),
                    ..Payment::tap(&lands)
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(1).is_err());
    assert_eq!(resolve_top(&go(2).unwrap()).exile.len(), 2);
}
