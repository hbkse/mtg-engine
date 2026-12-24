//! Behaviour tests for the green The Dark (DRK) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A creature with these keywords and no mana cost.
fn plain(name: &str, power: i32, toughness: i32, keywords: &[Keyword]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Test"],
        power,
        toughness,
    )
    .with_keywords(keywords)
}

/// Whippoorwill: the creature can't be regenerated, the damage can't be
/// prevented, and it's exiled when it dies.
#[test]
fn whippoorwill_dooms_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WHIPPOORWILL])
        .battlefield(P1, &[DRUDGE_SKELETONS])
        .hand(P0, &[SHOCK, REGENERATE])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 3)
        .build();
    let bird = s.find_on_battlefield(P0, &WHIPPOORWILL).unwrap();
    let bones = s.find_on_battlefield(P1, &DRUDGE_SKELETONS).unwrap();
    let at = || vec![Target::Object(bones)];
    let i = ability_index(&s, bird, "regenerated");
    let s = resolve_top(&activate(&s, P0, bird, i, at(), Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(&s, P0, &REGENERATE, at(), Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &SHOCK, at(), Payment::from_pool()));
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &DRUDGE_SKELETONS).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Whippoorwill: damage to that creature can't be prevented, nor dealt to
/// Pariah's bearer instead, by a static ability or a shield.
#[test]
fn whippoorwill_damage_stays() {
    let warden = plain("Warden", 5, 5, &[]).with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any),
            opponents_only: false,
            combat: None,
            to: Some(ObjectFilter::creature().you_control().other()),
            to_player: None,
        },
        instead: Instead::RedirectTo(ObjectFilter::attached_self()),
    }));
    let s = Scenario::new()
        .battlefield(P0, &[WHIPPOORWILL])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P1, warden)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bird = s.find_on_battlefield(P0, &WHIPPOORWILL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let warden = s.find_on_battlefield_named(P1, "Warden").unwrap();
    let damage = |s: &GameState| {
        let s = resolve_top(&cast(
            s,
            P0,
            &SHOCK,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        (
            s.object(giant).unwrap().damage,
            s.object(warden).unwrap().damage,
        )
    };
    assert_eq!(damage(&s), (0, 2));
    let i = ability_index(&s, bird, "regenerated");
    let at = vec![Target::Object(giant)];
    let s = resolve_top(&activate(&s, P0, bird, i, at, Payment::from_pool()).unwrap());
    assert_eq!(damage(&s), (2, 0));
}

/// Whippoorwill: the exile is a triggered ability (603.7), so the card can
/// leave the graveyard in response, and what it became is a new object
/// (400.7) that isn't exiled.
#[test]
fn whippoorwill_exiles_only_the_card_that_died() {
    let raise = CardDefinition::instant(OracleId::new("test-raise"), "Raise", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[WHIPPOORWILL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .card_in_hand(P0, raise)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bird = s.find_on_battlefield(P0, &WHIPPOORWILL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let at = || vec![Target::Object(bears)];
    let i = ability_index(&s, bird, "regenerated");
    let s = resolve_top(&activate(&s, P0, bird, i, at(), Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(&s, P0, &SHOCK, at(), Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let exiled = resolve_top(&s);
    assert_eq!(exiled_owned_by(&exiled, P1).len(), 1);
    let card = s.player(P1).graveyard[0];
    let raise = s.find_in_hand_named(P0, "Raise").unwrap();
    let to = vec![Target::Object(card)];
    let s = resolve_stack(&cast_from(&s, P0, raise, to, Payment::from_pool()).unwrap());
    assert!(exiled_owned_by(&s, P1).is_empty());
    assert_eq!(s.player(P1).hand.len(), 1);
}

#[test]
fn lurker_hides_from_spells_until_it_fights() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[LURKER, PRODIGAL_SORCERER, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lurker = bf(&s, P0, &LURKER);
    let mountain = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let target = vec![Target::Object(lurker)];
    assert!(try_cast(&s, P0, &SHOCK, target.clone(), mountain.clone()).is_err());
    let _ = use_ability(&s, P0, &PRODIGAL_SORCERER, "1 damage", target.clone()).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[lurker], P1);
    assert!(try_cast(&s, P0, &SHOCK, target, mountain).is_ok());
}

#[test]
fn tracker_trades_blows() {
    let s = Scenario::new()
        .battlefield(P0, &[TRACKER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))];
    let s =
        resolve_top(&use_ability(&s, P0, &TRACKER, "damage equal to its power", bears).unwrap());
    assert_eq!(s.permanents().count(), 0);
}
