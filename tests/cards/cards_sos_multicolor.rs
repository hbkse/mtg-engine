//! Behaviour tests for the multicolored Secrets of Strixhaven (SOS) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Resolves everything on the stack (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

#[test]
fn molten_note() {
    // X = 3: five mana spent, 5 damage; its controller's creatures untap.
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[MOLTEN_NOTE])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_x(
        &s,
        P0,
        &MOLTEN_NOTE,
        vec![Target::Object(angel)],
        3,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).map(|o| o.damage), None, "dealt 5, died");
    assert!(!s.object(bf(&s, P0, &SAVANNAH_LIONS)).unwrap().tapped);

    // Flashback {6}{R}{W}: eight mana spent, enough for a 1/7.
    let giant = CardDefinition::creature(
        OracleId::new("giant"),
        "Test Giant",
        "{0}",
        &["Giant"],
        1,
        7,
    );
    let s = Scenario::new()
        .permanent(P1, giant)
        .mana(P0, ManaType::Red, 7)
        .mana(P0, ManaType::White, 1)
        .graveyard(P0, &[MOLTEN_NOTE])
        .build();
    let giant = s.find_on_battlefield_named(P1, "Test Giant").unwrap();
    let card = s.find_in_graveyard(P0, &MOLTEN_NOTE).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(giant)],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield_named(P1, "Test Giant").is_none(),
        "8 damage"
    );
    exiled(&s, &MOLTEN_NOTE);
}

#[test]
fn spirit_mascot() {
    // Cards leaving your graveyard at once: one counter; casting a card
    // from it (flashback) is another event.
    let s = Scenario::new()
        .battlefield(P0, &[SPIRIT_MASCOT])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[SAVANNAH_LIONS, BEAR_CUB, MOLTEN_NOTE])
        .hand(P0, &[PULL_FROM_THE_GRAVE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let ox = bf(&s, P0, &SPIRIT_MASCOT);
    let counters = |s: &GameState| s.object(ox).unwrap().counter(&CounterKind::PlusOnePlusOne);
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &PULL_FROM_THE_GRAVE,
        vec![Target::Object(lions), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s), 1);

    let s = Scenario::new()
        .mana(P0, ManaType::Red, 7)
        .mana(P0, ManaType::White, 1)
        .add_to(&s);
    let note = s.find_in_graveyard(P0, &MOLTEN_NOTE).unwrap();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_from(
        &s,
        P0,
        note,
        vec![Target::Object(angel)],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(counters(&s), 2);
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

#[test]
fn applied_geometry() {
    // A token copy of a noncreature permanent that's also a 0/0 Fractal
    // creature, with six +1/+1 counters.
    let s = Scenario::new()
        .battlefield(P0, &[DIARY_OF_DREAMS])
        .hand(P0, &[APPLIED_GEOMETRY])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let diary = bf(&s, P0, &DIARY_OF_DREAMS);
    let s = resolve_all(&cast(
        &s,
        P0,
        &APPLIED_GEOMETRY,
        vec![Target::Object(diary)],
        Payment::from_pool(),
    ));
    let copies = tokens_named(&s, P0, "Diary of Dreams");
    assert_eq!(copies.len(), 1);
    let c = s.characteristics(copies[0]).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(
        c.subtypes.contains(&"Fractal".to_string()) && c.subtypes.contains(&"Book".to_string())
    );
    assert_eq!(
        (s.power(copies[0]), s.toughness(copies[0])),
        (Some(6), Some(6))
    );
}

#[test]
fn colossus_of_the_blood_age() {
    let s = Scenario::new()
        .hand(P0, &[COLOSSUS_OF_THE_BLOOD_AGE, FOREST, FOREST])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &COLOSSUS_OF_THE_BLOOD_AGE,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);

    // It dies: discard any number (here both Forests), draw that many plus one.
    let colossus = bf(&s, P0, &COLOSSUS_OF_THE_BLOOD_AGE);
    let kill = CardDefinition::instant(OracleId::new("kill"), "Kill It", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new().card_in_hand(P0, kill).add_to(&s);
    let kill = s.find_in_hand_named(P0, "Kill It").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            kill,
            vec![Target::Object(colossus)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 2);
    let s = choose(&s, P0, hand);
    assert_eq!(s.player(P0).hand.len(), 3, "discarded two, drew three");
}

#[test]
fn prismari_the_inspiration() {
    let s = Scenario::new()
        .battlefield(P0, &[PRISMARI_THE_INSPIRATION])
        .hand(P0, &[QUICK_STUDY, QUICK_STUDY])
        .library(P0, &[FOREST; 10])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let prismari = bf(&s, P0, &PRISMARI_THE_INSPIRATION);
    assert!(s.has_keyword(prismari, Keyword::Flying));
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(
        s.stack.len(),
        4,
        "the second's storm made one copy (the first's trigger waits)"
    );
}

#[test]
fn quandrix_the_proof() {
    // Cascade from Quandrix itself; a spell cast from the graveyard
    // (flashback) doesn't get cascade.
    let s = Scenario::new()
        .battlefield(P0, &[QUANDRIX_THE_PROOF])
        .graveyard(P0, &[MOLTEN_NOTE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 7)
        .mana(P0, ManaType::White, 1)
        .build();
    let note = s.find_in_graveyard(P0, &MOLTEN_NOTE).unwrap();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_from(
        &s,
        P0,
        note,
        vec![Target::Object(angel)],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "no cascade from the graveyard");
}

#[test]
fn moment_of_reckoning() {
    // The same mode twice: destroy two nonland permanents.
    let s = Scenario::new()
        .hand(P0, &[MOMENT_OF_RECKONING])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 4)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let card = s.find_in_hand(P0, &MOMENT_OF_RECKONING).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(lions), Target::Object(angel)])
            .modes(vec![0, 0])
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

#[test]
fn fix_whats_broken() {
    // Pay X = 1 life: each artifact and creature card with mana value 1.
    let s = Scenario::new()
        .hand(P0, &[FIX_WHATS_BROKEN])
        .graveyard(P0, &[SAVANNAH_LIONS, SERRA_ANGEL, LLANOWAR_ELVES])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast_x(&s, P0, &FIX_WHATS_BROKEN, vec![], 1, Payment::from_pool());
    assert_eq!(s.player(P0).life, 19, "paid X life");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn vicious_rivalry() {
    let s = Scenario::new()
        .hand(P0, &[VICIOUS_RIVALRY])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_x(&s, P0, &VICIOUS_RIVALRY, vec![], 2, Payment::from_pool());
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "mana value 5"
    );
}

#[test]
fn nita_forum_conciliator() {
    // Exile an opponent's instant, cast it with any type of mana: a spell
    // you don't own (a +1/+1 counter on each creature you control); it's
    // exiled instead of going to a graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[NITA_FORUM_CONCILIATOR, SAVANNAH_LIONS, BEAR_CUB])
        .graveyard(P1, &[QUICK_STUDY])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let nita = bf(&s, P0, &NITA_FORUM_CONCILIATOR);
    let bear = bf(&s, P0, &BEAR_CUB);
    let study = s.find_in_graveyard(P1, &QUICK_STUDY).unwrap();
    let s = activate(
        &s,
        P0,
        nita,
        1,
        vec![Target::Object(study)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let exiled_study = exiled(&s, &QUICK_STUDY);
    let s = cast_from(&s, P0, exiled_study, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "Nita triggers");
    let s = resolve_top(&s);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert_eq!(
        s.object(lions)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &QUICK_STUDY).is_none());
    exiled(&s, &QUICK_STUDY);
}

#[test]
fn dinas_guidance() {
    let s = Scenario::new()
        .hand(P0, &[DINAS_GUIDANCE])
        .library(P0, &[FOREST, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DINAS_GUIDANCE, vec![], Payment::from_pool()));
    let angel = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Serra Angel")
        .unwrap();
    let s = choose(&s, P0, vec![angel]);
    // Your choice: hand (0) or graveyard (1).
    let to_yard = option(&s, P0, 1);
    assert!(to_yard.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let to_hand = option(&s, P0, 0);
    assert!(to_hand.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(to_hand.player(P0).library.len(), 2);
}

#[test]
fn berta_wise_extrapolator() {
    // A counter on Berta: its controller chooses a color of mana to add.
    let s = Scenario::new()
        .battlefield(P0, &[BERTA_WISE_EXTRAPOLATOR])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let berta = bf(&s, P0, &BERTA_WISE_EXTRAPOLATOR);
    let s = activate_x(&s, P0, berta, 2, vec![], Payment::from_pool(), 2).unwrap();
    let s = resolve_top(&s);
    let fractal = s
        .permanents()
        .find(|o| o.card.name == "Fractal Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(s.power(fractal), Some(2));
    // Increment: a five-mana spell is more than its power 1.
    let s = Scenario::new()
        .hand(P0, &[MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .add_to(&s);
    let s = cast(&s, P0, &MUSES_ENCOURAGEMENT, vec![], Payment::from_pool());
    let s = resolve_top(&s); // increment
    let s = resolve_top(&s); // add one mana of any color: a choice
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::HybridMana { .. },
            ..
        })
    ));
    let s = option(&s, P0, 4);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Answers a trigger's target choice, if the engine asks for one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

#[test]
fn abigale_poet_laureate() {
    // Casting a creature spell prepares her; Heroic Stanza puts a counter.
    let s = Scenario::new()
        .battlefield(P0, &[ABIGALE_POET_LAUREATE_HEROIC_STANZA])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let abigale = bf(&s, P0, &ABIGALE_POET_LAUREATE_HEROIC_STANZA);
    assert!(s.has_keyword(abigale, Keyword::Flying));
    assert!(!is_prepared(&s, abigale));
    let s = resolve_all(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(is_prepared(&s, abigale));
    let s = cast_prepared(
        &s,
        P0,
        abigale,
        vec![Target::Object(abigale)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(!is_prepared(&s, abigale));
    let s = resolve_top(&s);
    assert_eq!(counters(&s, abigale), 1);
}

#[test]
fn abstract_paintmage() {
    // At the first main phase: {U}{R}, only for instants and sorceries.
    let red = CardDefinition::creature(
        OracleId::new("red-1"),
        "Test Goblin",
        "{R}",
        &["Goblin"],
        1,
        1,
    );
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[ABSTRACT_PAINTMAGE])
        .hand(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, red)
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let goblin = s.find_in_hand_named(P0, "Test Goblin").unwrap();
    assert!(cast_from(&s, P0, goblin, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn ark_of_hunger() {
    // Mill a card, play it this turn; it leaving the graveyard drains 1.
    let s = Scenario::new()
        .battlefield(P0, &[ARK_OF_HUNGER])
        .graveyard(P0, &[OPT])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let ark = bf(&s, P0, &ARK_OF_HUNGER);
    let s = resolve_top(&activate(&s, P0, ark, 1, vec![], Payment::default()).unwrap());
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    assert!(
        cast_from(&s, P0, opt, vec![], Payment::from_pool()).is_err(),
        "only the milled card"
    );
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the Ark triggers");
    let s = resolve_all(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn aziza_mage_tower_captain() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[AZIZA_MAGE_TOWER_CAPTAIN, SAVANNAH_LIONS])
            .hand(P0, &[QUICK_STUDY])
            .library(P0, &[FOREST; 6])
            .mana(P0, ManaType::Blue, 3)
    };
    // Three untapped creatures: tap them to copy the spell.
    let s = base().battlefield(P0, &[BEAR_CUB]).build();
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    let declined = option(&s, P0, 0);
    assert_eq!(declined.stack.len(), 1);
    let s = option(&s, P0, 1);
    assert!(
        s.permanents()
            .filter(|o| o.controller == P0)
            .all(|o| o.tapped)
    );
    assert_eq!(s.stack.len(), 2, "a copy");
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), 4);

    // Only two untapped creatures: nothing to do.
    let s = base().battlefield_tapped(P0, &[BEAR_CUB]).build();
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn blech_loafing_pest() {
    // Gaining life: a counter on each Pest and Insect, not on a Cat.
    let s = Scenario::new()
        .battlefield(P0, &[BLECH_LOAFING_PEST, CUBOID_COLONY, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GRAPPLE_WITH_DEATH])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_all(&cast(
        &s,
        P0,
        &GRAPPLE_WITH_DEATH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(counters(&s, bf(&s, P0, &BLECH_LOAFING_PEST)), 1);
    assert_eq!(
        counters(&s, bf(&s, P0, &CUBOID_COLONY)),
        2,
        "one more from its own increment"
    );
    assert_eq!(counters(&s, bf(&s, P0, &SAVANNAH_LIONS)), 0);
}

#[test]
fn bogwater_lumaret() {
    // It and another creature entering: 1 life each.
    let s = Scenario::new()
        .hand(P0, &[BOGWATER_LUMARET, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &BOGWATER_LUMARET,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 21);
    let s = resolve_all(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn borrowed_knowledge() {
    let base = || {
        Scenario::new()
            .hand(P0, &[BORROWED_KNOWLEDGE, FOREST, FOREST])
            .unknown_hand(P1, 4)
            .library(P0, &[FOREST; 6])
            .mana(P0, ManaType::Red, 3)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    // Draw as many as the target opponent holds.
    let s = resolve_top(&cast_mode(
        &base(),
        P0,
        &BORROWED_KNOWLEDGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    // Draw as many as were discarded.
    let s = resolve_top(&cast_mode(
        &base(),
        P0,
        &BORROWED_KNOWLEDGE,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 4);
}

#[test]
fn cauldron_of_essence() {
    let s = Scenario::new()
        .battlefield(P0, &[CAULDRON_OF_ESSENCE, SAVANNAH_LIONS])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let cauldron = bf(&s, P0, &CAULDRON_OF_ESSENCE);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = activate(
        &s,
        P0,
        cauldron,
        1,
        vec![Target::Object(angel)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(lions)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the sacrificed creature died");
    let s = resolve_all(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn colorstorm_stallion() {
    let s = Scenario::new()
        .battlefield(P0, &[COLORSTORM_STALLION])
        .hand(P0, &[QUICK_STUDY, MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let horse = bf(&s, P0, &COLORSTORM_STALLION);
    assert!(s.has_keyword(horse, Keyword::Haste));
    // Three mana: +1/+1 only.
    let s = resolve_all(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(s.power(horse), Some(4));
    assert!(tokens_named(&s, P0, "Colorstorm Stallion").is_empty());
    // Five mana: also a token copy.
    let s = cast(&s, P0, &MUSES_ENCOURAGEMENT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.power(horse), Some(5));
    assert_eq!(tokens_named(&s, P0, "Colorstorm Stallion").len(), 1);
}

#[test]
fn conciliators_duelist() {
    // Enters: draw a card, each player loses 1 life.
    let s = Scenario::new()
        .hand(P0, &[CONCILIATORS_DUELIST])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &CONCILIATORS_DUELIST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));

    // Repartee: exile the angel until the next end step.
    let s = Scenario::new()
        .battlefield(P0, &[CONCILIATORS_DUELIST])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let duelist = bf(&s, P0, &CONCILIATORS_DUELIST);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(duelist)],
        Payment::from_pool(),
    );
    let s = trigger_targets(&s, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    exiled(&s, &SERRA_ANGEL);
    let s = advance_until(&s, |s| s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.turn.step, Step::End);
}

#[test]
fn cuboid_colony() {
    // Flash; increment grows it on a two-mana spell.
    let s = Scenario::new()
        .battlefield(P0, &[CUBOID_COLONY])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let colony = bf(&s, P0, &CUBOID_COLONY);
    assert!(s.has_keyword(colony, Keyword::Flash) && s.has_keyword(colony, Keyword::Trample));
    let s = resolve_all(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, colony), 1);
}

#[test]
fn elemental_mascot() {
    let s = Scenario::new()
        .battlefield(P0, &[ELEMENTAL_MASCOT])
        .hand(P0, &[QUICK_STUDY, MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST, FOREST, LIGHTNING_BOLT, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 8)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bird = bf(&s, P0, &ELEMENTAL_MASCOT);
    let s = resolve_all(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(s.power(bird), Some(2));
    assert!(s.exile.is_empty());
    // Five mana: +1/+0 and the top card exiled, playable (the Bolt).
    let s = cast(&s, P0, &MUSES_ENCOURAGEMENT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.power(bird), Some(3));
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 17);
}

fn in_hand_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.player(p)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

#[test]
fn embrace_the_paradox() {
    let s = Scenario::new()
        .hand(P0, &[EMBRACE_THE_PARADOX])
        .library(P0, &[FOREST, OPT, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMBRACE_THE_PARADOX,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 3);
    let island = in_hand_named(&s, P0, "Island")[0];
    let s = choose(&s, P0, vec![island]);
    let island = bf(&s, P0, &ISLAND);
    assert!(s.object(island).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn essenceknit_scholar() {
    // A Pest as it enters.
    let s = Scenario::new()
        .hand(P0, &[ESSENCEKNIT_SCHOLAR])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &ESSENCEKNIT_SCHOLAR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Pest Token").len(), 1);

    // End step: a card only if a creature died under your control.
    let end = |victim: PlayerId| {
        let s = Scenario::new()
            .battlefield(P0, &[ESSENCEKNIT_SCHOLAR])
            .battlefield(victim, &[SAVANNAH_LIONS])
            .hand(P0, &[GRAPPLE_WITH_DEATH])
            .library(P0, &[FOREST, FOREST])
            .library(P1, &[FOREST, FOREST])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Green, 1)
            .build();
        let lions = bf(&s, victim, &SAVANNAH_LIONS);
        let s = resolve_all(&cast(
            &s,
            P0,
            &GRAPPLE_WITH_DEATH,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        ));
        advance_until(&s, |s| s.turn.number == 2)
    };
    assert_eq!(end(P0).player(P0).hand.len(), 1);
    assert_eq!(end(P1).player(P0).hand.len(), 0);
}

#[test]
fn fractal_mascot() {
    let s = Scenario::new()
        .hand(P0, &[FRACTAL_MASCOT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &FRACTAL_MASCOT, vec![], Payment::from_pool()));
    let s = trigger_targets(&s, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    let angel = s.object(angel).unwrap();
    assert!(angel.tapped);
    assert_eq!(angel.counter(&CounterKind::Named("stun".to_string())), 1);
    assert!(s.has_keyword(bf(&s, P0, &FRACTAL_MASCOT), Keyword::Trample));
}

#[test]
fn fractal_tender() {
    let run = |spell: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[FRACTAL_TENDER])
            .hand(P0, std::slice::from_ref(spell))
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 2])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = resolve_all(&cast(&s, P0, spell, vec![], Payment::from_pool()));
        let s = if s.pending.is_some() { keep_all(&s) } else { s };
        advance_until(&s, |s| s.turn.number == 2)
    };
    // Two mana isn't more than 3: no counter, no Fractal.
    assert!(tokens_named(&run(&BEAR_CUB), P0, "Fractal Token").is_empty());
    // Five mana: a counter, and a 3/3 Fractal at the end step.
    let s = run(&MUSES_ENCOURAGEMENT);
    let fractals = tokens_named(&s, P0, "Fractal Token");
    assert_eq!(fractals.len(), 1);
    assert_eq!(s.power(fractals[0]), Some(3));
}

#[test]
fn geometers_arthropod() {
    // X = 3: look at three, one to hand, the rest to the bottom.
    let s = Scenario::new()
        .battlefield(P0, &[GEOMETERS_ARTHROPOD])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MOLTEN_NOTE])
        .library(P0, &[FOREST, OPT, ISLAND, SWAMP])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_x(
        &s,
        P0,
        &MOLTEN_NOTE,
        vec![Target::Object(angel)],
        3,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let opt = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Opt")
        .unwrap();
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Swamp");
}

#[test]
fn grapple_with_death() {
    let s = Scenario::new()
        .battlefield(P1, &[CAULDRON_OF_ESSENCE])
        .hand(P0, &[GRAPPLE_WITH_DEATH])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let cauldron = bf(&s, P1, &CAULDRON_OF_ESSENCE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAPPLE_WITH_DEATH,
        vec![Target::Object(cauldron)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &CAULDRON_OF_ESSENCE).is_some());
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn growth_curve() {
    // One counter becomes two, then doubled to four.
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .counters(P0, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[GROWTH_CURVE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GROWTH_CURVE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, lions), 4);
}

#[test]
fn hardened_academic() {
    let s = Scenario::new()
        .battlefield(P0, &[HARDENED_ACADEMIC])
        .hand(P0, &[FOREST, PULL_FROM_THE_GRAVE])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let academic = bf(&s, P0, &HARDENED_ACADEMIC);
    assert!(s.has_keyword(academic, Keyword::Flying) && s.has_keyword(academic, Keyword::Haste));
    // Discard a card: lifelink until end of turn.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            academic,
            2,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.has_keyword(academic, Keyword::Lifelink));
    // A card leaving the graveyard: a counter on target creature you control.
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PULL_FROM_THE_GRAVE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let s = trigger_targets(&s, vec![Target::Object(academic)]);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, academic), 1);
}

#[test]
fn imperious_inkmage() {
    let s = Scenario::new()
        .hand(P0, &[IMPERIOUS_INKMAGE])
        .library(P0, &[FOREST, OPT, ISLAND])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &IMPERIOUS_INKMAGE,
        vec![],
        Payment::from_pool(),
    )));
    let top_two: Vec<ObjectId> = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P0, top_two);
    assert_eq!(s.player(P0).graveyard.len(), 2, "surveil 2");
    assert!(s.has_keyword(bf(&s, P0, &IMPERIOUS_INKMAGE), Keyword::Vigilance));
}

#[test]
fn inkling_mascot() {
    let s = Scenario::new()
        .battlefield(P0, &[INKLING_MASCOT])
        .hand(P0, &[GIANT_GROWTH])
        .library(P0, &[FOREST, OPT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cat = bf(&s, P0, &INKLING_MASCOT);
    assert!(!s.has_keyword(cat, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(cat)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(cat, Keyword::Flying));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1, "surveil 1");
}

#[test]
fn killians_confidence() {
    // +1/+1 and a card.
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[KILLIANS_CONFIDENCE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KILLIANS_CONFIDENCE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(lions), Some(3));
    assert_eq!(s.player(P0).hand.len(), 1);

    // From the graveyard: combat damage to a player lets you buy it back.
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, PLAINS])
        .graveyard(P0, &[KILLIANS_CONFIDENCE])
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let plains = bf(&s, P0, &PLAINS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lions], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(
        declined
            .find_in_graveyard(P0, &KILLIANS_CONFIDENCE)
            .is_some()
    );
    let s = pay(&s, P0, Some(Payment::tap(&[plains])));
    assert!(s.find_in_hand(P0, &KILLIANS_CONFIDENCE).is_some());
}

#[test]
fn kirol_history_buff() {
    // A card leaving the graveyard prepares Kirol; Pack a Punch mills a
    // card and gives two counters and trample.
    let s = Scenario::new()
        .battlefield(P0, &[KIROL_HISTORY_BUFF_PACK_A_PUNCH, SAVANNAH_LIONS])
        .hand(P0, &[PULL_FROM_THE_GRAVE])
        .graveyard(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let kirol = bf(&s, P0, &KIROL_HISTORY_BUFF_PACK_A_PUNCH);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert!(!is_prepared(&s, kirol));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &PULL_FROM_THE_GRAVE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(is_prepared(&s, kirol));
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .add_to(&s);
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            kirol,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&s, lions), 2);
    assert!(s.has_keyword(lions, Keyword::Trample));
    assert_eq!(s.player(P0).library.len(), 1, "milled a card");
}

#[test]
fn lluwen_exchange_student() {
    // Enters prepared; Pest Friend; exile a creature card to prepare again.
    let s = Scenario::new()
        .hand(P0, &[LLUWEN_EXCHANGE_STUDENT_PEST_FRIEND])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &LLUWEN_EXCHANGE_STUDENT_PEST_FRIEND,
        vec![],
        Payment::from_pool(),
    ));
    let lluwen = bf(&s, P0, &LLUWEN_EXCHANGE_STUDENT_PEST_FRIEND);
    assert!(is_prepared(&s, lluwen));
    let s = resolve_top(&cast_prepared(&s, P0, lluwen, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Pest Token").len(), 1);
    assert!(!is_prepared(&s, lluwen));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lluwen,
            1,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(bear)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(is_prepared(&s, lluwen));
    exiled(&s, &BEAR_CUB);
}

#[test]
fn lorehold_charm() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield(P1, &[CAULDRON_OF_ESSENCE])
            .graveyard(P0, &[LLANOWAR_ELVES, SERRA_ANGEL])
            .hand(P0, &[LOREHOLD_CHARM])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    // Each opponent sacrifices a nontoken artifact.
    let s = resolve_top(&cast_mode(
        &base(),
        P0,
        &LOREHOLD_CHARM,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &CAULDRON_OF_ESSENCE).is_some());
    // Return a creature card with mana value 2 or less (not the Angel).
    let s = base();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(cast_mode_err(&s, angel), "mana value 5");
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &LOREHOLD_CHARM,
        vec![Target::Object(elves)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    // +1/+1 and trample.
    let s = resolve_top(&cast_mode(
        &base(),
        P0,
        &LOREHOLD_CHARM,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert_eq!(s.power(lions), Some(3));
    assert!(s.has_keyword(lions, Keyword::Trample));
}

/// Whether casting the charm's second mode at this card is refused.
fn cast_mode_err(s: &GameState, target: ObjectId) -> bool {
    let card = s.find_in_hand(P0, &LOREHOLD_CHARM).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(target)])
            .mode(1)
            .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

#[test]
fn lorehold_the_historian() {
    // At the beginning of each opponent's upkeep: may discard a card to
    // draw one. That draw is its controller's first card of the (opponent's)
    // turn, so the instant drawn has miracle {2}: revealed, it's cast for
    // {2} as the miracle trigger resolves.
    let base = Scenario::new()
        .turn(3)
        .active_player(P0)
        .step(Step::End)
        .battlefield(P0, &[LOREHOLD_THE_HISTORIAN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FOREST])
        .library(P0, &[LIGHTNING_BOLT])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = advance_until(&base, |s| !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1);
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let kept = choose(&s, P0, vec![]);
    assert!(
        kept.find_in_hand(P0, &LIGHTNING_BOLT).is_none(),
        "no discard, no draw"
    );
    let s = choose(&s, P0, vec![forest]);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        matches!(&s.pending, Some(Decision::Miracle { player: P0, card, .. }) if *card == bolt)
    );
    let s = resolve_top(&option(&s, P0, 1));
    let payment = Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN))
    };
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], payment).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());

    // Only instant and sorcery cards in its controller's hand have miracle.
    let s = Scenario::new()
        .battlefield(P0, &[LOREHOLD_THE_HISTORIAN])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .hand(P1, &[WRATH_OF_GOD])
        .build();
    let has_miracle = |id| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Miracle(_)))
    };
    assert!(has_miracle(s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap()));
    assert!(!has_miracle(s.find_in_hand(P0, &BEAR_CUB).unwrap()));
    assert!(!has_miracle(s.find_in_hand(P1, &WRATH_OF_GOD).unwrap()));
}

#[test]
fn mind_into_matter() {
    // X = 2: draw two, then a permanent card with mana value 2 or less.
    let s = Scenario::new()
        .hand(P0, &[MIND_INTO_MATTER])
        .library(P0, &[SERRA_ANGEL, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MIND_INTO_MATTER,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 5"
    );
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn mind_roots() {
    let base = || {
        Scenario::new()
            .hand(P0, &[MIND_ROOTS])
            .hand(P1, &[FOREST, LIGHTNING_BOLT, OPT])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = resolve_top(&cast(
        &base(),
        P0,
        &MIND_ROOTS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let opt = s.find_in_hand(P1, &OPT).unwrap();
    // No land discarded: nothing more.
    let spells = choose(&s, P1, vec![bolt, opt]);
    assert!(spells.pending.is_none());
    assert_eq!(spells.player(P1).graveyard.len(), 2);
    // The Forest: you may put it onto the battlefield under your control.
    let s = choose(&s, P1, vec![forest, bolt]);
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_graveyard(P1, &FOREST).is_some());
    let s = option(&s, P0, 1);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
}

/// P0 gains 1 life by casting Grapple with Death at P1's Savannah Lions.
fn gain_one(s: &GameState) -> GameState {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[GRAPPLE_WITH_DEATH])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .add_to(s);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    resolve_all(&cast(
        &s,
        P0,
        &GRAPPLE_WITH_DEATH,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ))
}

#[test]
fn old_growth_educator() {
    let cast_it = |s: &GameState| {
        let s = Scenario::new()
            .hand(P0, &[OLD_GROWTH_EDUCATOR])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Green, 2)
            .add_to(s);
        let s = resolve_all(&cast(
            &s,
            P0,
            &OLD_GROWTH_EDUCATOR,
            vec![],
            Payment::from_pool(),
        ));
        let tree = bf(&s, P0, &OLD_GROWTH_EDUCATOR);
        assert!(s.has_keyword(tree, Keyword::Reach) && s.has_keyword(tree, Keyword::Vigilance));
        s.power(tree)
    };
    assert_eq!(cast_it(&Scenario::new().build()), Some(4));
    assert_eq!(cast_it(&gain_one(&Scenario::new().build())), Some(6));
}

#[test]
fn paradox_surveyor() {
    let s = Scenario::new()
        .hand(P0, &[PARADOX_SURVEYOR])
        .library(
            P0,
            &[OPT, SERRA_ANGEL, MOLTEN_NOTE, FOREST, BEAR_CUB, ISLAND],
        )
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PARADOX_SURVEYOR,
        vec![],
        Payment::from_pool(),
    )));
    let find = |s: &GameState, name: &str| {
        s.player(P0)
            .library
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
            .unwrap()
    };
    let angel = find(&s, "Serra Angel");
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "neither a land nor a card with {{X}}"
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.player(P0).hand.is_empty());
    let note = find(&s, "Molten Note");
    let s = choose(&s, P0, vec![note]);
    assert!(s.find_in_hand(P0, &MOLTEN_NOTE).is_some());
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.name,
        "Island",
        "the rest went under"
    );
}

#[test]
fn pest_mascot() {
    let s = Scenario::new().battlefield(P0, &[PEST_MASCOT]).build();
    let ape = bf(&s, P0, &PEST_MASCOT);
    assert!(s.has_keyword(ape, Keyword::Trample));
    let s = gain_one(&s);
    assert_eq!(counters(&s, ape), 1);
}

#[test]
fn practiced_scrollsmith() {
    // Exile a noncreature, nonland card from your graveyard; cast it until
    // the end of your next turn.
    let s = Scenario::new()
        .hand(P0, &[PRACTICED_SCROLLSMITH])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRACTICED_SCROLLSMITH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bf(&s, P0, &PRACTICED_SCROLLSMITH), Keyword::FirstStrike));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card"
    );
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(bolt)]));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn prismari_charm() {
    let base = || {
        Scenario::new()
            .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
            .hand(P0, &[PRISMARI_CHARM])
            .library(P0, &[FOREST, OPT, ISLAND])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    // Surveil 2, then draw.
    let s = resolve_top(&cast_mode(
        &base(),
        P0,
        &PRISMARI_CHARM,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    // 1 damage to each of two targets.
    let s = base();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &PRISMARI_CHARM,
        vec![Target::Player(P1), Target::Object(lions)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    // Or just one.
    let s = resolve_top(&cast_mode(
        &base(),
        P0,
        &PRISMARI_CHARM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.player(P1).life, 19);
    // Bounce a nonland permanent.
    let s = base();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &PRISMARI_CHARM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(2),
    ));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn proctors_gaze() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[PROCTORS_GAZE, PROCTORS_GAZE])
        .library(P0, &[OPT, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROCTORS_GAZE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    let forest = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Forest")
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
    // No target: still a search.
    let s = resolve_top(&cast(&s, P0, &PROCTORS_GAZE, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
}

#[test]
fn professor_dellian_fel() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFESSOR_DELLIAN_FEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST, FOREST])
        .build();
    let fel = bf(&s, P0, &PROFESSOR_DELLIAN_FEL);
    let loyalty = |s: &GameState| s.object(fel).unwrap().counter(&CounterKind::Loyalty);
    assert_eq!(loyalty(&s), 5);
    // +2: gain 3 life.
    let plus = resolve_top(&activate(&s, P0, fel, 0, vec![], Payment::default()).unwrap());
    assert_eq!((plus.player(P0).life, loyalty(&plus)), (23, 7));
    // 0: draw a card, lose 1 life.
    let zero = resolve_top(&activate(&s, P0, fel, 1, vec![], Payment::default()).unwrap());
    assert_eq!((zero.player(P0).hand.len(), zero.player(P0).life), (1, 19));
    // −3: destroy target creature.
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let minus = resolve_top(
        &activate(
            &s,
            P0,
            fel,
            2,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(minus.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(loyalty(&minus), 2);

    // −6: the emblem drains as much as you gain.
    let s = Scenario::new()
        .battlefield(P0, &[PROFESSOR_DELLIAN_FEL])
        .counters(P0, &PROFESSOR_DELLIAN_FEL, CounterKind::Loyalty, 1)
        .build();
    let fel = bf(&s, P0, &PROFESSOR_DELLIAN_FEL);
    let s = resolve_top(&activate(&s, P0, fel, 3, vec![], Payment::default()).unwrap());
    let s = gain_one(&s);
    let s = resolve_all(&trigger_targets(&s, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn pterafractyl() {
    // X = 2: a 3/2 flier, and 2 life.
    let s = Scenario::new()
        .hand(P0, &[PTERAFRACTYL])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_all(&cast_x(
        &s,
        P0,
        &PTERAFRACTYL,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let dino = bf(&s, P0, &PTERAFRACTYL);
    assert_eq!((s.power(dino), s.toughness(dino)), (Some(3), Some(2)));
    assert!(s.has_keyword(dino, Keyword::Flying));
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn pursue_the_past() {
    let s = Scenario::new()
        .hand(P0, &[PURSUE_THE_PAST, FOREST])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PURSUE_THE_PAST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 1);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 2, "discarded one, drew two");

    // Flashback {2}{R}{W}.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 1)
        .add_to(&s);
    let card = s.find_in_graveyard(P0, &PURSUE_THE_PAST).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = choose(&resolve_top(&s), P0, vec![]);
    assert_eq!(s.player(P0).life, 24);
    exiled(&s, &PURSUE_THE_PAST);
}

#[test]
fn quandrix_charm() {
    // Counter a spell unless its controller pays {2}.
    let s = Scenario::new()
        .hand(P0, &[OPT, QUANDRIX_CHARM])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt = spell_at(&s, 0);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &QUANDRIX_CHARM,
        vec![Target::Object(opt)],
        Payment::from_pool(),
        Some(0),
    ));
    let countered = pay(&s, P0, None);
    assert!(countered.stack.is_empty());
    assert!(countered.find_in_graveyard(P0, &OPT).is_some());
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.stack.len(), 1, "Opt stays");

    // Destroy an enchantment; base 5/5.
    let base = || {
        Scenario::new()
            .battlefield(P1, &[LIVING_HISTORY, SAVANNAH_LIONS])
            .hand(P0, &[QUANDRIX_CHARM])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let s = base();
    let history = bf(&s, P1, &LIVING_HISTORY);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &QUANDRIX_CHARM,
        vec![Target::Object(history)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_graveyard(P1, &LIVING_HISTORY).is_some());
    let s = base();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &QUANDRIX_CHARM,
        vec![Target::Object(lions)],
        Payment::from_pool(),
        Some(2),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(5), Some(5)));
}

#[test]
fn rapturous_moment() {
    let s = Scenario::new()
        .hand(P0, &[RAPTUROUS_MOMENT])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAPTUROUS_MOMENT,
        vec![],
        Payment::from_pool(),
    ));
    let two: Vec<ObjectId> = s.player(P0).hand[..2].to_vec();
    let s = choose(&s, P0, two);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 5);
}

#[test]
fn render_speechless() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P1, &[FOREST, LIGHTNING_BOLT])
        .hand(P0, &[RENDER_SPEECHLESS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RENDER_SPEECHLESS,
        vec![Target::Player(P1), Target::Object(lions)],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(counters(&s, lions), 2);
}

#[test]
fn resonating_lute() {
    // Lands tap for two mana of one color, for instants and sorceries.
    let red = CardDefinition::creature(
        OracleId::new("red-2"),
        "Test Goblin",
        "{R}",
        &["Goblin"],
        1,
        1,
    );
    let s = Scenario::new()
        .battlefield(P0, &[RESONATING_LUTE, ISLAND])
        .hand(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, red)
        .build();
    let island = bf(&s, P0, &ISLAND);
    let s = activate_for_mana(&s, P0, island, 1, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let goblin = s.find_in_hand_named(P0, "Test Goblin").unwrap();
    assert!(cast_from(&s, P0, goblin, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);

    // {T}: draw, only with seven or more cards in hand.
    let hand = |n: usize| {
        Scenario::new()
            .battlefield(P0, &[RESONATING_LUTE])
            .hand(P0, &vec![FOREST; n])
            .library(P0, &[ISLAND])
            .build()
    };
    let s = hand(6);
    assert!(
        activate(
            &s,
            P0,
            bf(&s, P0, &RESONATING_LUTE),
            1,
            vec![],
            Payment::default()
        )
        .is_err()
    );
    let s = hand(7);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bf(&s, P0, &RESONATING_LUTE),
            1,
            vec![],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 8);
}

#[test]
fn root_manipulation() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[ROOT_MANIPULATION])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROOT_MANIPULATION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(lions), Some(4));
    assert!(s.has_keyword(lions, Keyword::Menace));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[lions], P1));
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn sanar_unfinished_genius() {
    // Enters prepared.
    let cast_sanar = Scenario::new()
        .hand(P0, &[SANAR_UNFINISHED_GENIUS_WILD_IDEA])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cast_sanar = resolve_top(&cast(
        &cast_sanar,
        P0,
        &SANAR_UNFINISHED_GENIUS_WILD_IDEA,
        vec![],
        Payment::from_pool(),
    ));
    assert!(is_prepared(
        &cast_sanar,
        bf(&cast_sanar, P0, &SANAR_UNFINISHED_GENIUS_WILD_IDEA)
    ));

    let s = Scenario::new()
        .battlefield(P0, &[SANAR_UNFINISHED_GENIUS_WILD_IDEA])
        .prepared(P0, &SANAR_UNFINISHED_GENIUS_WILD_IDEA)
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sanar = bf(&s, P0, &SANAR_UNFINISHED_GENIUS_WILD_IDEA);
    // No instant or sorcery cast yet this turn.
    assert!(activate(&s, P0, sanar, 1, vec![], Payment::default()).is_err());
    let s = keep_all(&resolve_top(&cast(
        &s,
        P0,
        &OPT,
        vec![],
        Payment::from_pool(),
    )));
    let s = resolve_top(&activate(&s, P0, sanar, 1, vec![], Payment::default()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Treasure Token").len(), 1);

    // Wild Idea: search for an instant or sorcery card.
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .add_to(&s);
    let s = resolve_top(&cast_prepared(&s, P0, sanar, vec![], Payment::from_pool()).unwrap());
    let bolt = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
        .unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

#[test]
fn scolding_administrator() {
    let s = Scenario::new()
        .battlefield(P0, &[SCOLDING_ADMINISTRATOR, SAVANNAH_LIONS])
        .hand(P0, &[GIANT_GROWTH, GRAPPLE_WITH_DEATH])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let admin = bf(&s, P0, &SCOLDING_ADMINISTRATOR);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert!(s.has_keyword(admin, Keyword::Menace));
    // Repartee: a counter.
    let s = resolve_all(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(admin)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, admin), 1);
    // Grapple with Death targets it too (a second counter), then it dies
    // with its counters: onto the Lions.
    let s = cast(
        &s,
        P0,
        &GRAPPLE_WITH_DEATH,
        vec![Target::Object(admin)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(lions)]));
    assert_eq!(counters(&s, lions), 2);

    // Without counters (sacrificed to the Cauldron) it doesn't trigger.
    let s = Scenario::new()
        .battlefield(P0, &[SCOLDING_ADMINISTRATOR, CAULDRON_OF_ESSENCE])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let admin = bf(&s, P0, &SCOLDING_ADMINISTRATOR);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = activate(
        &s,
        P0,
        bf(&s, P0, &CAULDRON_OF_ESSENCE),
        1,
        vec![Target::Object(bear)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(admin)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(s.pending.is_none());
    assert_eq!(
        s.stack.len(),
        2,
        "the Cauldron's ability and its trigger only"
    );
}

#[test]
fn silverquill_charm() {
    let base = || {
        Scenario::new()
            .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
            .hand(P0, &[SILVERQUILL_CHARM])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = base();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SILVERQUILL_CHARM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(counters(&s, angel), 2);
    // Exile a creature with power 2 or less (not the 4-power Angel).
    let s = base();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SILVERQUILL_CHARM,
        vec![Target::Object(lions)],
        Payment::from_pool(),
        Some(1),
    ));
    exiled(&s, &SAVANNAH_LIONS);
    let s = base();
    let card = s.find_in_hand(P0, &SILVERQUILL_CHARM).unwrap();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(angel)])
                .mode(1)
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&cast_mode(
        &base(),
        P0,
        &SILVERQUILL_CHARM,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
}

#[test]
fn snooping_page() {
    let s = Scenario::new()
        .battlefield(P0, &[SNOOPING_PAGE])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[GIANT_GROWTH])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let page = bf(&s, P0, &SNOOPING_PAGE);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_all(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(page)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[page], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: angel,
                    attacker: page
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "can't be blocked this turn"
    );
    // Combat damage to a player: draw a card, lose 1 life.
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);
    assert_eq!((s.player(P0).hand.len(), s.player(P0).life), (1, 19));
}

#[test]
fn spectacular_skywhale() {
    let s = Scenario::new()
        .battlefield(P0, &[SPECTACULAR_SKYWHALE])
        .hand(P0, &[QUICK_STUDY, MUSES_ENCOURAGEMENT])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let whale = bf(&s, P0, &SPECTACULAR_SKYWHALE);
    assert!(s.has_keyword(whale, Keyword::Flying));
    // Three mana: +3/+0.
    let s = resolve_all(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!((s.power(whale), counters(&s, whale)), (Some(4), 0));
    // Five mana: three counters instead.
    let s = resolve_top(&cast(
        &s,
        P0,
        &MUSES_ENCOURAGEMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, whale), 3);
    assert_eq!((s.power(whale), s.toughness(whale)), (Some(7), Some(7)));
}

#[test]
fn splatter_technique() {
    let base = || {
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL, PROFESSOR_DELLIAN_FEL])
            .battlefield(P0, &[SAVANNAH_LIONS])
            .hand(P0, &[SPLATTER_TECHNIQUE])
            .library(P0, &[FOREST; 4])
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = resolve_top(&cast_mode(
        &base(),
        P0,
        &SPLATTER_TECHNIQUE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P0).hand.len(), 4);
    let s = resolve_top(&cast_mode(
        &base(),
        P0,
        &SPLATTER_TECHNIQUE,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    let fel = bf(&s, P1, &PROFESSOR_DELLIAN_FEL);
    assert_eq!(s.object(fel).unwrap().counter(&CounterKind::Loyalty), 1);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn stadium_tidalmage() {
    // Enters: may loot.
    let s = Scenario::new()
        .hand(P0, &[STADIUM_TIDALMAGE, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &STADIUM_TIDALMAGE,
        vec![],
        Payment::from_pool(),
    )));
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 1);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 2, "drew");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());

    // Attacks: again.
    let s = Scenario::new()
        .battlefield(P0, &[STADIUM_TIDALMAGE])
        .library(P0, &[ISLAND])
        .build();
    let mage = bf(&s, P0, &STADIUM_TIDALMAGE);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[mage], P1));
    let s = option(&s, P0, 1);
    assert!(
        s.find_in_graveyard(P0, &ISLAND).is_some(),
        "drew it, then discarded it (the only card in hand)"
    );
}

#[test]
fn startled_relic_sloth() {
    let s = Scenario::new()
        .battlefield(P0, &[STARTLED_RELIC_SLOTH])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let sloth = bf(&s, P0, &STARTLED_RELIC_SLOTH);
    assert!(s.has_keyword(sloth, Keyword::Trample) && s.has_keyword(sloth, Keyword::Lifelink));
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(bolt)]));
    exiled(&s, &LIGHTNING_BOLT);
}

#[test]
fn stirring_honormancer() {
    // Two creatures (it and the Lions): look at two, one to hand, one to
    // the graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[STIRRING_HONORMANCER])
        .library(P0, &[OPT, ISLAND, FOREST])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &STIRRING_HONORMANCER,
        vec![],
        Payment::from_pool(),
    )));
    let opt = s.player(P0).library[0];
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn stress_dream() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[STRESS_DREAM])
        .library(P0, &[OPT, ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRESS_DREAM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let island = s.player(P0).library[1];
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let library: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(library, ["Forest", "Opt"], "the other on the bottom");
}

#[test]
fn suspend_aggression() {
    // The Angel and the top card are exiled; each owner may play theirs
    // until the end of their next turn.
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SUSPEND_AGGRESSION])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUSPEND_AGGRESSION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let angel = exiled(&s, &SERRA_ANGEL);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(
        s.play_permissions
            .iter()
            .any(|p| p.card == angel && p.player == P1)
    );
    assert!(
        !s.play_permissions
            .iter()
            .any(|p| p.card == angel && p.player == P0)
    );
    assert!(
        s.play_permissions
            .iter()
            .any(|p| p.card == bolt && p.player == P0)
    );
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn tam_observant_sequencer() {
    let s = Scenario::new()
        .battlefield(P0, &[TAM_OBSERVANT_SEQUENCER_DEEP_SIGHT])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let tam = bf(&s, P0, &TAM_OBSERVANT_SEQUENCER_DEEP_SIGHT);
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert!(is_prepared(&s, tam));
    let s = resolve_top(&cast_prepared(&s, P0, tam, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn teachers_pest() {
    // {B}{G}: back from the graveyard, tapped.
    let s = Scenario::new()
        .graveyard(P0, &[TEACHERS_PEST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_graveyard(P0, &TEACHERS_PEST).unwrap();
    let s = resolve_top(&activate(&s, P0, card, 2, vec![], Payment::default()).unwrap());
    let pest = bf(&s, P0, &TEACHERS_PEST);
    assert!(s.object(pest).unwrap().tapped);
    assert!(s.has_keyword(pest, Keyword::Menace));

    // Attacks: 1 life.
    let s = Scenario::new().battlefield(P0, &[TEACHERS_PEST]).build();
    let pest = bf(&s, P0, &TEACHERS_PEST);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[pest], P1));
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn traumatic_critique() {
    let s = Scenario::new()
        .hand(P0, &[TRAUMATIC_CRITIQUE])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &TRAUMATIC_CRITIQUE,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn vibrant_outburst() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[VIBRANT_OUTBURST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIBRANT_OUTBURST,
        vec![Target::Player(P1), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(angel).unwrap().tapped);
}

#[test]
fn visionarys_dance() {
    let s = Scenario::new()
        .hand(P0, &[VISIONARYS_DANCE])
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VISIONARYS_DANCE,
        vec![],
        Payment::from_pool(),
    ));
    let elementals = tokens_named(&s, P0, "Elemental Token");
    assert_eq!(elementals.len(), 2);
    assert!(s.has_keyword(elementals[0], Keyword::Flying));

    // {2}, discard it: look at two, one to hand, one to the graveyard.
    let s = Scenario::new()
        .hand(P0, &[VISIONARYS_DANCE])
        .library(P0, &[OPT, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let dance = s.find_in_hand(P0, &VISIONARYS_DANCE).unwrap();
    let s = resolve_top(&activate(&s, P0, dance, 0, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P0, &VISIONARYS_DANCE).is_some());
    let opt = s.player(P0).library[0];
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

#[test]
fn wilt_in_the_heat() {
    let base = || {
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .graveyard(P0, &[BEAR_CUB])
            .hand(P0, &[WILT_IN_THE_HEAT, PULL_FROM_THE_GRAVE])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
    };
    // Two mana isn't enough on its own.
    let s = base().build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast(
            &s,
            P0,
            &WILT_IN_THE_HEAT,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    // After a card left the graveyard it costs {R}{W}; the Angel is exiled.
    let s = base().mana(P0, ManaType::Black, 3).build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PULL_FROM_THE_GRAVE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILT_IN_THE_HEAT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    exiled(&s, &SERRA_ANGEL);
}

#[test]
fn witherbloom_charm() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield(P1, &[LLANOWAR_ELVES, SERRA_ANGEL])
            .hand(P0, &[WITHERBLOOM_CHARM])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    // You may sacrifice a permanent to draw two.
    let s = resolve_top(&cast_mode(
        &base(),
        P0,
        &WITHERBLOOM_CHARM,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 0);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = choose(&s, P0, vec![lions]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    // Gain 5.
    let s = resolve_top(&cast_mode(
        &base(),
        P0,
        &WITHERBLOOM_CHARM,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.player(P0).life, 25);
    // Destroy a nonland permanent with mana value 2 or less.
    let s = base();
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &WITHERBLOOM_CHARM,
        vec![Target::Object(elves)],
        Payment::from_pool(),
        Some(2),
    ));
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
}

#[test]
fn witherbloom_the_balancer() {
    // Affinity for creatures: three creatures make it {3}{B}{G}; and an
    // instant or sorcery gets it too.
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WITHERBLOOM_THE_BALANCER, GRAPPLE_WITH_DEATH])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITHERBLOOM_THE_BALANCER,
        vec![],
        Payment::from_pool(),
    ));
    let dragon = bf(&s, P0, &WITHERBLOOM_THE_BALANCER);
    assert!(s.has_keyword(dragon, Keyword::Flying) && s.has_keyword(dragon, Keyword::Deathtouch));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    // Grapple with Death ({1}{B}{G}) has affinity for creatures too: {B}{G}
    // with four creatures (the generic part can't go below zero).
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .add_to(&s);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAPPLE_WITH_DEATH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn zaffai_and_the_tempests() {
    let free = || Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    let bolt_p1 = || vec![Target::Player(P1)];
    let s = Scenario::new()
        .battlefield(P0, &[ZAFFAI_AND_THE_TEMPESTS])
        .hand(
            P0,
            &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT, BEAR_CUB],
        )
        .mana(P0, ManaType::Red, 1)
        .build();
    // Not a creature spell.
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], free()).is_err());
    // A Bolt paid for the usual way doesn't use it (rule 601.3)...
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        bolt_p1(),
        Payment::from_pool(),
    ));
    // ... the next one is free, once.
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, bolt_p1(), free()));
    assert_eq!(s.player(P1).life, 14);
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, bolt_p1(), free()).is_err());
}

#[test]
fn social_snub() {
    let base = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[SOCIAL_SNUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 2);
    // No creature as it's cast: no copy; one sacrifice each, one drain.
    let s = cast(
        &base.clone().build(),
        P0,
        &SOCIAL_SNUB,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger");
    let s = resolve_top(&s);
    let s = choose(&s, P1, vec![bf(&s, P1, &SAVANNAH_LIONS)]);
    assert!(s.stack.is_empty(), "{:?}", s.pending);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());

    // With a creature: copy it. The copy resolves first (P0's Bear Cub
    // and one of P1's creatures), then the original (P1's other one).
    let s = base.battlefield(P0, &[BEAR_CUB]).build();
    let s = cast(&s, P0, &SOCIAL_SNUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "triggered");
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.stack.len(), 2, "the copy is on the stack");
    let s = resolve_top(&s);
    let s = choose(&s, P1, vec![bf(&s, P1, &SAVANNAH_LIONS)]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![bf(&s, P1, &SERRA_ANGEL)])
    } else {
        s
    };
    assert!(s.stack.is_empty());
    assert!(s.player(P1).graveyard.len() == 2, "both of P1's creatures");
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Rule 603.10a: a card cast with flashback left the graveyard, and it
/// still did after the spell resolved (and was exiled): Wilt costs {R}{W}.
#[test]
fn wilt_in_the_heat_after_a_flashback_spell_resolved() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[THINK_TWICE])
        .hand(P0, &[WILT_IN_THE_HEAT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            think,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    exiled(&s, &THINK_TWICE);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILT_IN_THE_HEAT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    exiled(&s, &SERRA_ANGEL);
}

#[test]
fn moment_of_reckoning_returns_only_nonland_permanent_cards() {
    let s = Scenario::new()
        .hand(P0, &[MOMENT_OF_RECKONING])
        .graveyard(P0, &[DARKSTEEL_CITADEL, BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 4)
        .build();
    let citadel = s.find_in_graveyard(P0, &DARKSTEEL_CITADEL).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &MOMENT_OF_RECKONING).unwrap();
    let cast = |target| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(target)])
                .modes(vec![1])
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast(citadel).is_err(), "an artifact land isn't nonland");
    let s = resolve_top(&cast(cub).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Lorehold, the Historian's miracle {2} on a split card with fuse: cast
/// from the hand, it may be fused, for one miracle cost (702.102a, 702.94a).
#[test]
fn lorehold_the_historian_casts_a_fused_spell_for_miracle() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[LOREHOLD_THE_HISTORIAN, FOREST, FOREST])
        .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM])
        .library(P0, &[WEAR_TEAR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    let mut s = s;
    // Its first-upkeep ability may ask; the miracle's reveal is the answer 1.
    while !matches!(s.pending, Some(Decision::Miracle { .. })) {
        s = match s.pending {
            Some(_) => option(&s, P0, 0),
            None => advance_until(&s, |s| s.pending.is_some()),
        };
    }
    let s = resolve_top(&option(&s, P0, 1));
    let split = s.find_in_hand(P0, &WEAR_TEAR).unwrap();
    let targets = [bf(&s, P1, &SOL_RING), bf(&s, P1, &GLORIOUS_ANTHEM)];
    let miracle = Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &FOREST))
    };
    let cast = GameAction::cast(P0, split)
        .fused()
        .targets(targets.map(Target::Object).to_vec())
        .payment(miracle);
    let s = resolve_stack(&act(&s, cast.build()));
    assert!(s.permanents_controlled_by(P1).is_empty());
}
