//! Behaviour tests for the black Mirrodin Besieged (MBS) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| {
            s.object(**id)
                .is_some_and(|o| o.controller == player && o.card.name == name)
        })
        .count()
}

/// Black Sun's Zenith: "Put X -1/-1 counters on each creature. Shuffle Black
/// Sun's Zenith into its owner's library."
#[test]
fn black_suns_zenith_shrinks_every_creature_and_shuffles_itself_away() {
    let s = Scenario::new()
        .hand(P0, &[BLACK_SUNS_ZENITH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BLACK_SUNS_ZENITH,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "2/2 minus 2"
    );
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
    assert!(s.find_in_graveyard(P0, &BLACK_SUNS_ZENITH).is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Caustic Hound: "When this creature dies, each player loses 4 life."
#[test]
fn caustic_hound_drains_everyone_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CAUSTIC_HOUND])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let hound = s.find_on_battlefield(P0, &CAUSTIC_HOUND).unwrap();
    let c = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hound)],
        Payment::from_pool(),
    ));
    assert!(
        c.find_on_battlefield(P0, &CAUSTIC_HOUND).is_some(),
        "4/4 survives one"
    );
    let c = settle(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hound)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P0, &CAUSTIC_HOUND).is_none());
    assert_eq!(c.player(P0).life, 16);
    assert_eq!(c.player(P1).life, 16);
}

/// Flensermite: infect and lifelink: damage gives poison counters and gains
/// life (rule 120.3, 702.15).
#[test]
fn flensermite_poisons_and_gains_life() {
    let s = Scenario::new().battlefield(P0, &[FLENSERMITE]).build();
    let id = s.find_on_battlefield(P0, &FLENSERMITE).unwrap();
    let s = hit_unblocked(&s, id);
    assert_eq!(s.player(P1).poison(), 1);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).life, 21);
}

/// Flesh-Eater Imp: "Flying, infect. Sacrifice a creature: This creature gets
/// +1/+1 until end of turn."
#[test]
fn flesh_eater_imp_grows_by_sacrificing_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FLESH_EATER_IMP, GRIZZLY_BEARS])
        .build();
    let imp = s.find_on_battlefield(P0, &FLESH_EATER_IMP).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(imp, Keyword::Flying) && s.has_keyword(imp, Keyword::Infect));
    let i = ability_index(&s, imp, "Sacrifice a creature");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            imp,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!((c.power(imp), c.toughness(imp)), (Some(3), Some(3)));
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Gruesome Encore: "Put target creature card from an opponent's graveyard
/// onto the battlefield under your control. It gains haste. Exile it at the
/// beginning of the next end step."
#[test]
fn gruesome_encore_borrows_a_creature_for_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[GRUESOME_ENCORE])
        .graveyard(P1, &[HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GRUESOME_ENCORE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent's graveyard only"
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &GRUESOME_ENCORE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let id = c.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(c.has_keyword(id, Keyword::Haste));
    let c = settle(&advance_until(&c, |s| s.turn.step == Step::End));
    assert!(c.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(
        c.exile
            .iter()
            .any(|e| c.object(*e).is_some_and(|o| o.card.name == "Hill Giant")),
        "exiled, not in a graveyard"
    );
}

/// Horrifying Revelation: "Target player discards a card, then mills a card."
/// Ruling: if one can't happen the other still does.
#[test]
fn horrifying_revelation_discards_then_mills() {
    let s = Scenario::new()
        .hand(P0, &[HORRIFYING_REVELATION])
        .hand(P1, &[ISLAND])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &HORRIFYING_REVELATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P1).hand.len(), 0);
    assert_eq!(c.player(P1).library.len(), 1);
    assert_eq!(c.player(P1).graveyard.len(), 2);
    let empty = Scenario::new()
        .hand(P0, &[HORRIFYING_REVELATION])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let e = resolve_top(&cast(
        &empty,
        P0,
        &HORRIFYING_REVELATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(e.player(P1).library.len(), 1, "still mills");
}

/// Morbid Plunder: "Return up to two target creature cards from your
/// graveyard to your hand."
#[test]
fn morbid_plunder_returns_up_to_two_creature_cards() {
    let s = Scenario::new()
        .hand(P0, &[MORBID_PLUNDER])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MORBID_PLUNDER,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
    let two = resolve_top(&cast(
        &s,
        P0,
        &MORBID_PLUNDER,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(two.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(two.find_in_hand(P0, &HILL_GIANT).is_some());
    let none = resolve_top(&cast(&s, P0, &MORBID_PLUNDER, vec![], Payment::from_pool()));
    assert_eq!(none.player(P0).hand.len(), 0);
}

/// Nested Ghoul: "Whenever a source deals damage to this creature, create a
/// 2/2 black Phyrexian Zombie creature token." Ruling: once for each source,
/// even when they deal damage simultaneously.
#[test]
fn nested_ghoul_makes_a_zombie_per_damaging_source() {
    let s = Scenario::new()
        .battlefield(P0, &[NESTED_GHOUL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let ghoul = s.find_on_battlefield(P0, &NESTED_GHOUL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[ghoul], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: bears,
                    attacker: ghoul,
                },
                BlockDeclaration {
                    blocker: giant,
                    attacker: ghoul,
                },
            ],
        )
        .build(),
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(count_named(&s, P0, "Phyrexian Zombie Token"), 2);
    let z = s
        .battlefield
        .iter()
        .copied()
        .find(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name == "Phyrexian Zombie Token")
        })
        .unwrap();
    let c = s.characteristics(z).unwrap();
    assert!(c.has_subtype("Phyrexian") && c.has_subtype("Zombie"));
    assert_eq!((s.power(z), s.toughness(z)), (Some(2), Some(2)));
}

/// Phyresis: "Enchanted creature has infect."
#[test]
fn phyresis_gives_infect() {
    let s = Scenario::new()
        .hand(P0, &[PHYRESIS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYRESIS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Infect));
}

/// Phyrexian Crusader: "First strike, protection from red and from white.
/// Infect."
#[test]
fn phyrexian_crusader_has_protection_from_red_and_white() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PHYREXIAN_CRUSADER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let id = s.find_on_battlefield(P0, &PHYREXIAN_CRUSADER).unwrap();
    assert!(s.has_keyword(id, Keyword::FirstStrike) && s.has_keyword(id, Keyword::Infect));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(id)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Phyrexian Vatmother: "Infect. At the beginning of your upkeep, you get a
/// poison counter."
#[test]
fn phyrexian_vatmother_poisons_its_controller_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[PHYREXIAN_VATMOTHER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).poison(), 1);
}

/// Sangromancer: "Flying. Whenever a creature an opponent controls dies, you
/// may gain 3 life. Whenever an opponent discards a card, you may gain 3
/// life."
#[test]
fn sangromancer_gains_life_from_opposing_deaths_and_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[SANGROMANCER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, HORRIFYING_REVELATION])
        .hand(P1, &[ISLAND])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let c = resolve_top(&resolve_top(&c));
    let yes = option(&c, P0, 1);
    assert_eq!(yes.player(P0).life, 23);
    let no = option(&c, P0, 0);
    assert_eq!(no.player(P0).life, 20);
    let d = cast(
        &yes,
        P0,
        &HORRIFYING_REVELATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let d = resolve_top(&resolve_top(&d));
    let d = option(&d, P0, 1);
    assert_eq!(d.player(P0).life, 26, "discard trigger");
}

/// Scourge Servant: a 3/3 with infect.
#[test]
fn scourge_servant_has_infect() {
    let s = Scenario::new().battlefield(P0, &[SCOURGE_SERVANT]).build();
    let id = s.find_on_battlefield(P0, &SCOURGE_SERVANT).unwrap();
    assert!(s.has_keyword(id, Keyword::Infect));
    let h = hit_unblocked(&s, id);
    assert_eq!(h.player(P1).poison(), 3);
}

/// Septic Rats: "Whenever this creature attacks, if defending player is
/// poisoned, it gets +1/+1 until end of turn."
#[test]
fn septic_rats_grows_against_a_poisoned_player() {
    let mut poisoned = Scenario::new().battlefield(P0, &[SEPTIC_RATS]).build();
    poisoned.player_mut(P1).set_poison(1);
    let rats = poisoned.find_on_battlefield(P0, &SEPTIC_RATS).unwrap();
    let s = to_declare_attackers(&poisoned);
    let s = settle(&attack(&s, P0, &[rats], P1));
    assert_eq!((s.power(rats), s.toughness(rats)), (Some(3), Some(3)));
    let clean = Scenario::new().battlefield(P0, &[SEPTIC_RATS]).build();
    let rats = clean.find_on_battlefield(P0, &SEPTIC_RATS).unwrap();
    let s = to_declare_attackers(&clean);
    let s = attack(&s, P0, &[rats], P1);
    assert!(s.stack.is_empty(), "no trigger");
    assert_eq!(s.power(rats), Some(2));
}

/// Spread the Sickness: "Destroy target creature, then proliferate."
#[test]
fn spread_the_sickness_destroys_then_proliferates() {
    let s = Scenario::new()
        .hand(P0, &[SPREAD_THE_SICKNESS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &SPREAD_THE_SICKNESS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![Target::Object(angel)]);
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(
        c.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
}

/// Virulent Wound: "Put a -1/-1 counter on target creature. When that creature
/// dies this turn, its controller gets a poison counter." Ruling: not if it
/// survives.
#[test]
fn virulent_wound_poisons_when_the_creature_dies() {
    let s = Scenario::new()
        .hand(P0, &[VIRULENT_WOUND, VIRULENT_WOUND])
        .battlefield(P1, &[MEMNITE, HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let memnite = s.find_on_battlefield(P1, &MEMNITE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = settle(&cast(
        &s,
        P0,
        &VIRULENT_WOUND,
        vec![Target::Object(memnite)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &MEMNITE).is_none());
    assert_eq!(c.player(P1).poison(), 1);
    let c = settle(&cast(
        &c,
        P0,
        &VIRULENT_WOUND,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P1).poison(), 1, "the Giant survived");
}
