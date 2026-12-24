//! Behaviour tests for the white Commander 2014 (C14) cards, checked
//! against their Oracle texts and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// `player`'s permanents named `name`.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().name.starts_with(name))
        .collect()
}

/// Angel of the Dire Hour, cast from hand as creatures attack: they're all
/// exiled; the others aren't.
#[test]
fn angel_of_the_dire_hour_exiles_the_attackers() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
            .hand(P0, &[ANGEL_OF_THE_DIRE_HOUR]),
        P0,
    )
    .build();
    let attackers = [bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT)];
    let s = act(&attack(&s, P1, &attackers, P0), GameAction::pass(P1));
    let s = play(&s, P0, &ANGEL_OF_THE_DIRE_HOUR, vec![]);
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 2);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &ANGEL_OF_THE_DIRE_HOUR).is_some());
}

/// Angel of the Dire Hour: put onto the battlefield from hand, it wasn't
/// cast, so it doesn't trigger (the ruling).
#[test]
fn angel_of_the_dire_hour_put_onto_the_battlefield_does_nothing() {
    let sneak = CardDefinition::instant(OracleId::new("test-sneak"), "Sneak", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(ObjectFilter::card_in_hand().you_own())),
    );
    let s = Scenario::new()
        .hand(P0, &[ANGEL_OF_THE_DIRE_HOUR])
        .card_in_hand(P0, sneak)
        .build();
    let sneak = s.find_in_hand_named(P0, "Sneak").unwrap();
    let s = resolve_top(&cast_from(&s, P0, sneak, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &ANGEL_OF_THE_DIRE_HOUR).is_some());
    assert!(s.stack.is_empty());
}

/// Angelic Field Marshal: with no commander its lieutenant ability gives
/// nothing.
#[test]
fn angelic_field_marshal_without_a_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_FIELD_MARSHAL, GRIZZLY_BEARS])
        .build();
    let marshal = bf(&s, P0, &ANGELIC_FIELD_MARSHAL);
    assert_eq!(pt(&s, marshal), (3, 3));
    assert!(s.has_keyword(marshal, Keyword::Flying));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Vigilance));
}

/// Hallowed Spiritkeeper: creature cards in the graveyard as its trigger
/// resolves, itself among them only if it's still there (the ruling).
#[test]
fn hallowed_spiritkeeper_counts_the_graveyard_on_resolution() {
    let s = plenty(
        plenty(
            Scenario::new()
                .battlefield(P0, &[HALLOWED_SPIRITKEEPER])
                .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
                .hand(P0, &[MURDER, CREMATE])
                .unknown_library(P0, 2),
            P0,
        ),
        P1,
    )
    .build();
    let keeper = bf(&s, P0, &HALLOWED_SPIRITKEEPER);
    let s = play(&s, P0, &MURDER, vec![Target::Object(keeper)]);
    let there = resolve_top(&s);
    let spirits = named(&there, P0, "Spirit");
    assert_eq!(spirits.len(), 3);
    assert_eq!(pt(&there, spirits[0]), (1, 1));
    assert!(there.has_keyword(spirits[0], Keyword::Flying));
    let card = s.find_in_graveyard(P0, &HALLOWED_SPIRITKEEPER).unwrap();
    let gone = resolve_stack(&play(&s, P0, &CREMATE, vec![Target::Object(card)]));
    assert_eq!(named(&gone, P0, "Spirit").len(), 2);
}

/// Comeuppance: combat damage from creatures is prevented, and each is
/// dealt as much; it isn't combat damage and Comeuppance is its source.
#[test]
fn comeuppance_deals_creatures_their_own_damage() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[GRIZZLY_BEARS, WALL_OF_STONE, VAMPIRE_NIGHTHAWK])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[COMEUPPANCE]),
        P0,
    )
    .build();
    let attackers = [
        bf(&s, P1, &GRIZZLY_BEARS),
        bf(&s, P1, &VAMPIRE_NIGHTHAWK),
        bf(&s, P1, &SERRA_ANGEL),
    ];
    let s = act(&attack(&s, P1, &attackers, P0), GameAction::pass(P1));
    let s = play(&s, P0, &COMEUPPANCE, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let hawk = s.find_on_battlefield(P1, &VAMPIRE_NIGHTHAWK);
    assert_eq!(s.object(hawk.unwrap()).unwrap().damage, 2, "a 2/3");
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL);
    assert!(angel.is_none(), "4 damage to a 4/4");
}

/// Comeuppance: a noncreature source's controller is dealt the damage, for
/// damage to you and to a planeswalker you control; a creature's ability is
/// the creature; your own sources aren't prevented.
#[test]
fn comeuppance_answers_noncreature_sources_and_abilities() {
    let s = plenty(
        plenty(
            Scenario::new()
                .battlefield(P1, &[PRODIGAL_SORCERER])
                .permanent(P0, test_jace())
                .battlefield(P0, &[GRIZZLY_BEARS])
                .hand(P0, &[COMEUPPANCE, SHOCK])
                .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, SHOCK]),
            P0,
        ),
        P1,
    )
    .build();
    let jace = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| *id != bf(&s, P0, &GRIZZLY_BEARS))
        .unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &COMEUPPANCE, vec![]);
    let loyalty = |s: &GameState| s.object(jace).unwrap().counter(&CounterKind::Loyalty);
    let before = loyalty(&s);
    let turn = |s: &GameState| act(s, GameAction::pass(P0));
    let s = play(&turn(&s), P1, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
    let s = play(&turn(&s), P1, &LIGHTNING_BOLT, vec![Target::Object(jace)]);
    assert_eq!((loyalty(&s), s.player(P1).life), (before, 14));
    // Not the creatures you control.
    let s = play(&turn(&s), P1, &SHOCK, vec![Target::Object(bears)]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 14);
    let s = turn(&s);
    let ping = use_ability(
        &s,
        P1,
        &PRODIGAL_SORCERER,
        "damage",
        vec![Target::Player(P0)],
    );
    let s = resolve_top(&ping.unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 14));
    assert!(s.find_in_graveyard(P1, &PRODIGAL_SORCERER).is_some());
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 18, "a source you control");
}

/// Benevolent Offering: three Spirits each, then 2 life for each creature.
#[test]
fn benevolent_offering_gives_each_player_spirits_and_life() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[BENEVOLENT_OFFERING]),
        P0,
    )
    .build();
    let s = play(&s, P0, &BENEVOLENT_OFFERING, vec![]);
    for (p, life) in [(P0, 28), (P1, 26)] {
        let spirits = named(&s, p, "Spirit");
        assert_eq!(spirits.len(), 3);
        assert!(s.has_keyword(spirits[0], Keyword::Flying));
        assert_eq!(s.player(p).life, life);
    }
}

/// Nahiri's +2: a Kor Soldier, and you may attach an Equipment to it.
#[test]
fn nahiri_the_lithomancer_makes_and_equips_a_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRI_THE_LITHOMANCER, BONESPLITTER])
        .build();
    let splitter = bf(&s, P0, &BONESPLITTER);
    let s = use_ability(&s, P0, &NAHIRI_THE_LITHOMANCER, "+2", vec![]).unwrap();
    let asked = resolve_top(&s);
    let with = choose(&asked, P0, vec![splitter]);
    let soldier = named(&with, P0, "Kor Soldier")[0];
    assert_eq!(pt(&with, soldier), (3, 1));
    assert_eq!(with.object(splitter).unwrap().attached_to, Some(soldier));
    let without = choose(&asked, P0, vec![]);
    let soldier = named(&without, P0, "Kor Soldier")[0];
    assert_eq!(pt(&without, soldier), (1, 1));
}

/// Nahiri's −2: an Equipment card from hand or graveyard, or none.
#[test]
fn nahiri_the_lithomancer_puts_an_equipment_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRI_THE_LITHOMANCER])
        .hand(P0, &[BONESPLITTER, SOL_RING])
        .graveyard(P0, &[DARKSTEEL_AXE])
        .graveyard(P1, &[BONESPLITTER])
        .build();
    let s = use_ability(&s, P0, &NAHIRI_THE_LITHOMANCER, "−2", vec![]).unwrap();
    let asked = resolve_top(&s);
    let axe = asked.find_in_graveyard(P0, &DARKSTEEL_AXE).unwrap();
    let splitter = asked.find_in_hand(P0, &BONESPLITTER).unwrap();
    let s = choose(&asked, P0, vec![axe]);
    assert!(s.find_on_battlefield(P0, &DARKSTEEL_AXE).is_some());
    let s = choose(&asked, P0, vec![splitter]);
    assert!(s.find_on_battlefield(P0, &BONESPLITTER).is_some());
    let s = choose(&asked, P0, vec![]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
}

/// Nahiri's −10: Stoneforged Blade, indestructible, equip {0}.
#[test]
fn nahiri_the_lithomancer_makes_the_stoneforged_blade() {
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRI_THE_LITHOMANCER, GRIZZLY_BEARS])
        .counters(P0, &NAHIRI_THE_LITHOMANCER, CounterKind::Loyalty, 7)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = use_ability(&s, P0, &NAHIRI_THE_LITHOMANCER, "−10", vec![]).unwrap();
    let s = resolve_top(&s);
    let blade = named(&s, P0, "Stoneforged Blade")[0];
    assert!(s.has_keyword(blade, Keyword::Indestructible));
    let i = ability_index(&s, blade, "Equip");
    let s = activate(
        &s,
        P0,
        blade,
        i,
        vec![Target::Object(bears)],
        Payment::default(),
    );
    let s = resolve_top(&s.unwrap());
    assert_eq!(pt(&s, bears), (7, 7));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
}

/// Fell the Mighty: every creature with greater power than the target's as
/// it resolves (the ruling), hexproof or not; never the target.
#[test]
fn fell_the_mighty_compares_with_the_target_on_resolution() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, STORMSURGE_KRAKEN])
            .hand(P0, &[FELL_THE_MIGHTY, GIANT_GROWTH]),
        P0,
    )
    .build();
    let target = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &FELL_THE_MIGHTY,
        vec![Target::Object(target)],
        Payment::from_pool(),
    );
    let plain = resolve_top(&s);
    assert!(plain.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(plain.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    for (p, card) in [
        (P0, &SERRA_ANGEL),
        (P1, &HILL_GIANT),
        (P1, &STORMSURGE_KRAKEN),
    ] {
        assert!(plain.find_in_graveyard(p, card).is_some(), "{card}");
    }
    // Grown to 5/5 in response: nothing is greater.
    let grown = resolve_top(&play(&s, P0, &GIANT_GROWTH, vec![Target::Object(target)]));
    assert!(grown.stack.is_empty());
    assert_eq!(grown.permanents().count(), 5);
}

/// Deploy to the Front: every creature on the battlefield counts.
#[test]
fn deploy_to_the_front_counts_every_creature() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[DEPLOY_TO_THE_FRONT]),
        P0,
    )
    .build();
    let s = play(&s, P0, &DEPLOY_TO_THE_FRONT, vec![]);
    assert_eq!(named(&s, P0, "Soldier").len(), 3);
}
