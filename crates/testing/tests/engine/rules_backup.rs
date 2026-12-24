//! Backup (rule 702.165): an enters trigger that puts +1/+1 counters on
//! target creature and, if that's another creature, grants it the abilities
//! printed below backup until end of turn; "becomes the target of a backup
//! ability".

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn backup_flier() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-backup"),
        "Backup flier",
        "{0}",
        &["Soldier"],
        1,
        1,
    )
    .with_ability(Ability::Keyword(Keyword::Trample))
    .with_backup(
        2,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::Keyword(Keyword::Lifelink),
        ],
    )
}

/// Casts the backup creature and resolves it; its backup ability waits for
/// its target.
fn cast_backup(s: &GameState) -> GameState {
    let s = Scenario::new().card_in_hand(P0, backup_flier()).add_to(s);
    let card = s.find_in_hand_named(P0, "Backup flier").unwrap();
    resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .build(),
    ))
}

fn has(s: &GameState, id: ObjectId, k: Keyword) -> bool {
    s.has_keyword(id, k)
}

/// Rules 702.165 / 702.165a / 702.165c: on another creature, the counters and the
/// abilities printed below backup (not those above it) until end of turn.
#[test]
fn backup_on_another_creature_grants_the_abilities_below_it() {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_backup(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert!(has(&s, bear, Keyword::Flying));
    assert!(has(&s, bear, Keyword::Lifelink));
    assert!(
        !has(&s, bear, Keyword::Trample),
        "printed above backup: not granted"
    );
    let flier = s.find_on_battlefield_named(P0, "Backup flier").unwrap();
    assert!(has(&s, flier, Keyword::Flying), "it keeps its own");

    // Until end of turn.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!has(&s, bear, Keyword::Flying));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Rule 702.165a: on itself, only the counters.
#[test]
fn backup_on_itself_puts_counters_only() {
    let s = cast_backup(&Scenario::new().build());
    let flier = s.find_on_battlefield_named(P0, "Backup flier").unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(flier)]));
    assert_eq!(
        s.object(flier)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(s.continuous_effects.len(), 0, "nothing granted");
}

/// Rule 702.165a: what a backup ability targets "becomes the target of a
/// backup ability"; Mirror-Shield Hoplite copies it, once each turn.
#[test]
fn becoming_the_target_of_a_backup_ability_mirror_shield_hoplite() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRROR_SHIELD_HOPLITE, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hoplite = s.find_on_battlefield(P0, &MIRROR_SHIELD_HOPLITE).unwrap();
    let s = cast_backup(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    // Hoplite's trigger is on the stack over the backup ability.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    // The copy: its controller may choose new targets (707.10c).
    let s = choose_targets(&s, P0, vec![Target::Object(hoplite)]);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "the copy didn't trigger it again");
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(
        s.object(hoplite)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert!(has(&s, bear, Keyword::Flying) && has(&s, hoplite, Keyword::Flying));
}

/// An ability that isn't backup doesn't trigger Mirror-Shield Hoplite.
#[test]
fn a_targeted_ability_that_isnt_backup_doesnt_trigger_mirror_shield_hoplite() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRROR_SHIELD_HOPLITE, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pumper = CardDefinition::creature(
        OracleId::new("test-pump"),
        "Pumper",
        "{0}",
        &["Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("pump"),
    );
    let s = Scenario::new().card_in_hand(P0, pumper).add_to(&s);
    let card = s.find_in_hand_named(P0, "Pumper").unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .build(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(s.stack.len(), 1);
}

/// Rule 702.165b: a token that's a copy of a permanent with backup keeps
/// the order of its abilities: its backup grants what was printed below
/// backup (flying, lifelink), not what was above it (trample).
#[test]
fn a_token_copy_keeps_what_is_printed_below_backup() {
    let mirror = CardDefinition::instant(OracleId::new("test-backup-mirror"), "Mirror", "{0}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                tapped: false,
            },
        );
    let s = Scenario::new()
        .permanent(P0, backup_flier())
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, mirror)
        .build();
    let flier = s.find_on_battlefield_named(P0, "Backup flier").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Mirror").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(flier)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(has(&s, bear, Keyword::Flying));
    assert!(has(&s, bear, Keyword::Lifelink));
    assert!(!has(&s, bear, Keyword::Trample));
}

/// Rule 702.165d: the abilities backup grants are fixed as it's put on the
/// stack: the creature losing all its abilities before it resolves doesn't
/// change what the target gains.
#[test]
fn backup_grants_what_it_had_when_put_on_the_stack() {
    let hush = CardDefinition::instant(OracleId::new("test-backup-hush"), "Hush", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Continuous {
            what: Objects::Target(0),
            kind: mtg_engine::state::ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, hush)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_backup(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let flier = s.find_on_battlefield_named(P0, "Backup flier").unwrap();
    let card = s.find_in_hand_named(P0, "Hush").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(flier)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!has(&s, flier, Keyword::Flying), "lost its abilities");
    let s = resolve_top(&s);
    assert!(has(&s, bear, Keyword::Flying));
    assert!(has(&s, bear, Keyword::Lifelink));
}
