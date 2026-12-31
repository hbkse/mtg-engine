//! Behaviour tests for The Lost Caverns of Ixalan (LCI) black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Primordial Gnawer: "When this creature dies, discover 3": past a land
/// and a five-drop to a three-or-less, cast free.
#[test]
fn primordial_gnawer_discovers_three_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIMORDIAL_GNAWER])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, PRIMORDIAL_GNAWER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let gnawer = s.find_on_battlefield(P0, &PRIMORDIAL_GNAWER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(gnawer)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the discover cast");
    };
    assert_eq!(s.object(card).unwrap().card.name, "Grizzly Bears");
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 2, "the rest on the bottom");
    assert!(s.exile.is_empty());
}

/// Bitter Triumph: destroy target creature or planeswalker, discarding a
/// card or paying 3 life as it's cast.
#[test]
fn bitter_triumph_costs_a_card_or_three_life() {
    let s = Scenario::new()
        .hand(P0, &[BITTER_TRIUMPH, SHOCK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let with = |additional: Vec<AdditionalCost>| {
        try_cast(
            &s,
            P0,
            &BITTER_TRIUMPH,
            vec![Target::Object(bears)],
            Payment {
                additional,
                ..Payment::from_pool()
            },
        )
    };
    assert!(with(vec![]).is_err(), "one of the two must be paid");
    let s1 = resolve_top(&with(vec![AdditionalCost::Discard(shock)]).unwrap());
    assert!(s1.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s1.find_in_graveyard(P0, &SHOCK).is_some());
    assert_eq!(s1.player(P0).life, 20);
    let s2 = resolve_top(&with(vec![AdditionalCost::PayLife]).unwrap());
    assert!(s2.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s2.player(P0).life, 17);
    assert!(s2.find_in_hand(P0, &SHOCK).is_some());
}

/// Bloodthorn Flail: +2/+1; equip by paying {3} or discarding a card.
#[test]
fn bloodthorn_flail_equips_for_three_or_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODTHORN_FLAIL, BEAR_CUB])
        .hand(P0, &[SHOCK])
        .build();
    let flail = s.find_on_battlefield(P0, &BLOODTHORN_FLAIL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let equip = ability_index(&s, flail, "Equip");
    let go = |s: &GameState, payment: Payment| {
        activate(s, P0, flail, equip, vec![Target::Object(cub)], payment)
    };
    assert!(
        go(&s, Payment::default()).is_err(),
        "no card named, no {{3}}"
    );
    let s1 = resolve_top(
        &go(
            &s,
            Payment {
                additional: vec![AdditionalCost::Discard(shock)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s1.power(cub), s1.toughness(cub)), (Some(4), Some(3)));
    let rich = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let s2 = resolve_top(&go(&rich, Payment::from_pool()).unwrap());
    assert_eq!(s2.object(flail).unwrap().attached_to, Some(cub));
    assert!(s2.find_in_hand(P0, &SHOCK).is_some());
}

/// Tithing Blade makes each opponent sacrifice a creature; crafted with a
/// creature, Consuming Sepulcher drains 1 each upkeep.
#[test]
fn tithing_blade_and_consuming_sepulcher() {
    let s = Scenario::new()
        .hand(P0, &[TITHING_BLADE_CONSUMING_SEPULCHER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TITHING_BLADE_CONSUMING_SEPULCHER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[TITHING_BLADE_CONSUMING_SEPULCHER, BEAR_CUB])
        .graveyard(P0, &[MIND_STONE])
        .mana(P0, ManaType::Black, 5)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let blade = s
        .find_on_battlefield(P0, &TITHING_BLADE_CONSUMING_SEPULCHER)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stone = s.find_in_graveyard(P0, &MIND_STONE).unwrap();
    assert!(
        try_craft(&s, P0, blade, &[stone]).is_err(),
        "not a creature"
    );
    let s = craft(&s, P0, blade, &[cub]);
    assert!(
        s.find_on_battlefield_named(P0, "Consuming Sepulcher")
            .is_some()
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

/// Visage of Dread makes an opponent discard an artifact or creature card
/// you choose; crafted with two creatures, Dread Osseosaur may mill two as
/// it enters.
#[test]
fn visage_of_dread_and_dread_osseosaur() {
    let s = Scenario::new()
        .hand(P0, &[VISAGE_OF_DREAD_DREAD_OSSEOSAUR])
        .hand(P1, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VISAGE_OF_DREAD_DREAD_OSSEOSAUR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = if s.pending.is_some() {
        let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_hand(P1, &SHOCK).is_some(),
        "not an artifact or creature"
    );

    let s = Scenario::new()
        .battlefield(P0, &[VISAGE_OF_DREAD_DREAD_OSSEOSAUR, BEAR_CUB])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let visage = s
        .find_on_battlefield(P0, &VISAGE_OF_DREAD_DREAD_OSSEOSAUR)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_craft(&s, P0, visage, &[cub]).is_err(), "two creatures");
    let s = craft(&s, P0, visage, &[cub, bears]);
    let osseosaur = s.find_on_battlefield_named(P0, "Dread Osseosaur").unwrap();
    assert!(s.has_keyword(osseosaur, Keyword::Menace));
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).library.len(), 1, "milled two");
}

/// Passes to P0's end step and resolves what triggered there, stopping at a
/// decision.
fn lci_b_end_step(s: &GameState) -> GameState {
    through_end_step(s)
}

/// Deep Goblin Skulltaker: "At the beginning of your end step, if you
/// descended this turn, put a +1/+1 counter on this creature" (rule 700.11):
/// a permanent card put into your graveyard this turn, even one gone since.
#[test]
fn deep_goblin_skulltaker_grows_if_you_descended() {
    let quiet = Scenario::new()
        .battlefield(P0, &[DEEP_GOBLIN_SKULLTAKER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard_this_turn(P0, &[LIGHTNING_BOLT])
        .build();
    let goblin = quiet
        .find_on_battlefield(P0, &DEEP_GOBLIN_SKULLTAKER)
        .unwrap();
    assert!(quiet.has_keyword(goblin, Keyword::Menace));
    let quiet = lci_b_end_step(&quiet);
    assert_eq!(
        quiet.power(goblin),
        Some(2),
        "an instant card isn't a descent"
    );

    let s = Scenario::new()
        .battlefield(P0, &[DEEP_GOBLIN_SKULLTAKER])
        .graveyard_this_turn(P0, &[GRIZZLY_BEARS])
        .build();
    let s = lci_b_end_step(&s);
    assert_eq!(s.power(goblin), Some(3));
}

/// Stalactite Stalker grows if you descended; sacrificed, it gives -X/-X
/// where X is its power as it last existed.
#[test]
fn stalactite_stalker_grows_then_shrinks_a_creature_by_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[STALACTITE_STALKER])
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .graveyard_this_turn(P0, &[GRIZZLY_BEARS])
        .build();
    let stalker = s.find_on_battlefield(P0, &STALACTITE_STALKER).unwrap();
    let s = lci_b_end_step(&s);
    assert_eq!(s.power(stalker), Some(2));

    let s = Scenario::new()
        .battlefield(P0, &[STALACTITE_STALKER])
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .counters(P0, &STALACTITE_STALKER, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let stalker = s.find_on_battlefield(P0, &STALACTITE_STALKER).unwrap();
    let dreadmaw = s.find_on_battlefield(P1, &COLOSSAL_DREADMAW).unwrap();
    let index = ability_index(&s, stalker, "Sacrifice this creature");
    let s = activate(
        &s,
        P0,
        stalker,
        index,
        vec![Target::Object(dreadmaw)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.object(stalker).is_none(), "sacrificed");
    let s = resolve_top(&s);
    assert_eq!(s.power(dreadmaw), Some(6 - 3));
    assert_eq!(s.toughness(dreadmaw), Some(6 - 3));
}

/// Broodrage Mycoid makes a Fungus that can't block, only if you descended.
#[test]
fn broodrage_mycoid_makes_a_fungus_if_you_descended() {
    let quiet = Scenario::new().battlefield(P0, &[BROODRAGE_MYCOID]).build();
    let quiet = lci_b_end_step(&quiet);
    assert!(
        quiet
            .find_on_battlefield_named(P0, "Fungus Token")
            .is_none()
    );

    let s = Scenario::new()
        .battlefield(P0, &[BROODRAGE_MYCOID])
        .creature_died_this_turn(true)
        .build();
    let s = lci_b_end_step(&s);
    let fungus = s.find_on_battlefield_named(P0, "Fungus Token").unwrap();
    assert_eq!(s.power(fungus), Some(1));
    assert!(s.characteristics(fungus).unwrap().has_subtype("Fungus"));
}

/// Canonized in Blood: a +1/+1 counter on target creature you control if
/// you descended; {5}{B}{B}, sacrifice it: a 4/3 flying Vampire Demon.
#[test]
fn canonized_in_blood_counters_and_makes_a_vampire_demon() {
    let s = Scenario::new()
        .battlefield(P0, &[CANONIZED_IN_BLOOD, GRIZZLY_BEARS])
        .graveyard_this_turn(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));

    let s = Scenario::new()
        .battlefield(P0, &[CANONIZED_IN_BLOOD])
        .mana(P0, ManaType::Black, 7)
        .build();
    let canonized = s.find_on_battlefield(P0, &CANONIZED_IN_BLOOD).unwrap();
    let index = ability_index(&s, canonized, "Vampire Demon");
    let s = resolve_top(&activate(&s, P0, canonized, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(canonized).is_none());
    let demon = s
        .find_on_battlefield_named(P0, "Vampire Demon Token")
        .unwrap();
    assert_eq!((s.power(demon), s.toughness(demon)), (Some(4), Some(3)));
    assert!(s.has_keyword(demon, Keyword::Flying));
}

/// Corpses of the Lost: a Skeleton Pirate that gets +1/+0 and haste; at
/// your end step, if you descended, you may pay 1 life to return it to hand.
#[test]
fn corpses_of_the_lost_pumps_skeletons_and_returns_for_a_life() {
    let s = Scenario::new()
        .hand(P0, &[CORPSES_OF_THE_LOST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast(&s, P0, &CORPSES_OF_THE_LOST, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let pirate = s
        .find_on_battlefield_named(P0, "Skeleton Pirate Token")
        .unwrap();
    assert_eq!((s.power(pirate), s.toughness(pirate)), (Some(3), Some(2)));
    assert!(s.has_keyword(pirate, Keyword::Haste));
    let quiet = through_end_step(&s);
    assert!(
        quiet
            .find_on_battlefield(P0, &CORPSES_OF_THE_LOST)
            .is_some()
    );

    let s = Scenario::new()
        .battlefield(P0, &[CORPSES_OF_THE_LOST])
        .graveyard_this_turn(P0, &[GRIZZLY_BEARS])
        .build();
    let s = lci_b_end_step(&s);
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_in_hand(P0, &CORPSES_OF_THE_LOST).is_some());
}

/// Bloodletter of Aclazotz: an opponent loses twice the life during your
/// turn, from damage too (the damage, and its lifelink, unchanged); not on
/// their turn.
#[test]
fn bloodletter_of_aclazotz_doubles_opponents_life_loss_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODLETTER_OF_ACLAZOTZ])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bloodletter = s.find_on_battlefield(P0, &BLOODLETTER_OF_ACLAZOTZ).unwrap();
    assert!(s.has_keyword(bloodletter, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 14);

    let s = Scenario::new()
        .battlefield(P0, &[BLOODLETTER_OF_ACLAZOTZ])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17, "not an opponent's loss on your turn");
}

/// Aclazotz attacking: the opponent discards a card (a land discarded
/// makes a Bat); with an empty hand, you draw instead.
#[test]
fn aclazotz_makes_opponents_discard_or_draws() {
    let position = |hand: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[ACLAZOTZ_DEEPEST_BETRAYAL_TEMPLE_OF_THE_DEAD])
            .hand(P1, hand)
            .library(P0, &[SWAMP])
            .step(Step::DeclareAttackers)
            .build()
    };
    let s = position(&[MOUNTAIN]);
    let aclazotz = s
        .find_on_battlefield(P0, &ACLAZOTZ_DEEPEST_BETRAYAL_TEMPLE_OF_THE_DEAD)
        .unwrap();
    assert!(s.has_keyword(aclazotz, Keyword::Flying));
    assert!(s.has_keyword(aclazotz, Keyword::Lifelink));
    let s = attack(&s, P0, &[aclazotz], P1);
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty(), "discarded the Mountain");
    // The discard triggered the Bat.
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Bat Token").is_some());
    assert!(s.player(P0).hand.is_empty());

    let s = position(&[]);
    let aclazotz = s
        .find_on_battlefield(P0, &ACLAZOTZ_DEEPEST_BETRAYAL_TEMPLE_OF_THE_DEAD)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[aclazotz], P1));
    assert_eq!(s.player(P0).hand.len(), 1, "couldn't discard: you draw");
}

/// Aclazotz dies and returns tapped as Temple of the Dead, which transforms
/// back only if a player has one or fewer cards in hand, as a sorcery.
#[test]
fn aclazotz_returns_tapped_as_temple_of_the_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[ACLAZOTZ_DEEPEST_BETRAYAL_TEMPLE_OF_THE_DEAD])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let aclazotz = s
        .find_on_battlefield(P0, &ACLAZOTZ_DEEPEST_BETRAYAL_TEMPLE_OF_THE_DEAD)
        .unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(aclazotz)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let temple = s
        .find_on_battlefield(P0, &ACLAZOTZ_DEEPEST_BETRAYAL_TEMPLE_OF_THE_DEAD)
        .unwrap();
    assert_eq!(face_name(&s, temple), "Temple of the Dead");
    assert!(s.object(temple).unwrap().tapped);

    let position = |hand: &[OracleId]| {
        Scenario::new()
            .battlefield_transformed(P0, &[ACLAZOTZ_DEEPEST_BETRAYAL_TEMPLE_OF_THE_DEAD])
            .hand(P0, hand)
            .hand(P1, hand)
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = position(&[SWAMP, SWAMP]);
    let temple = s
        .find_on_battlefield(P0, &ACLAZOTZ_DEEPEST_BETRAYAL_TEMPLE_OF_THE_DEAD)
        .unwrap();
    let index = ability_index(&s, temple, "Transform this land");
    assert!(
        activate(&s, P0, temple, index, vec![], Payment::from_pool()).is_err(),
        "both players have two cards"
    );
    let s = position(&[SWAMP]);
    let temple = s
        .find_on_battlefield(P0, &ACLAZOTZ_DEEPEST_BETRAYAL_TEMPLE_OF_THE_DEAD)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, temple, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, temple), "Aclazotz, Deepest Betrayal");
}

/// Abyssal Gorestalker: each player sacrifices two creatures of their
/// choice.
#[test]
fn abyssal_gorestalker_makes_each_player_sacrifice_two() {
    let s = Scenario::new()
        .hand(P0, &[ABYSSAL_GORESTALKER])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Black, 6)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ABYSSAL_GORESTALKER,
        vec![],
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![cub, bears]);
    let s = choose(&s, P1, vec![lions, angel]);
    assert!(s.find_on_battlefield(P0, &ABYSSAL_GORESTALKER).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Acolyte of Aclazotz: {T}, sacrifice another creature or artifact to
/// drain 1.
#[test]
fn acolyte_of_aclazotz_drains_by_sacrificing_another() {
    let s = Scenario::new()
        .battlefield(P0, &[ACOLYTE_OF_ACLAZOTZ, BEAR_CUB])
        .build();
    let acolyte = s.find_on_battlefield(P0, &ACOLYTE_OF_ACLAZOTZ).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, acolyte, "loses 1 life");
    let go = |sacrificed: ObjectId| {
        activate(
            &s,
            P0,
            acolyte,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sacrificed)],
                ..Payment::default()
            },
        )
    };
    assert!(go(acolyte).is_err(), "another creature or artifact");
    let s = resolve_top(&go(cub).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Another Chance: you may mill two, then return up to two creature cards
/// from your graveyard to hand.
#[test]
fn another_chance_mills_then_returns_creatures() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[ANOTHER_CHANCE])
            .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS, SHOCK])
            .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = setup();
    let s = resolve_top(&cast(&s, P0, &ANOTHER_CHANCE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).library.len(), 1, "milled two");
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant isn't a creature card"
    );
    let s = choose(&s, P0, vec![cub, bears]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());

    // Declining the mill: only the graveyard's creatures.
    let s = setup();
    let s = resolve_top(&cast(&s, P0, &ANOTHER_CHANCE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).library.len(), 3);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Bringer of the Last Gift: cast, every other creature is sacrificed and
/// every creature card that was in a graveyard before comes back under its
/// owner's control (not the ones just sacrificed).
#[test]
fn bringer_of_the_last_gift_reanimates_everything_but_the_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[BRINGER_OF_THE_LAST_GIFT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BRINGER_OF_THE_LAST_GIFT,
        vec![],
        Payment::from_pool(),
    )));
    // Sacrificed: stay in the graveyard.
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    // Already there: back, each under its owner's control.
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(
        s.find_on_battlefield(P0, &BRINGER_OF_THE_LAST_GIFT)
            .is_some()
    );
}

/// Chupacabra Echo: -X/-X on an opponent's creature, X the permanent cards
/// in your graveyard.
#[test]
fn chupacabra_echo_shrinks_by_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[CHUPACABRA_ECHO])
        .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING, BEAR_CUB, SHOCK])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHUPACABRA_ECHO,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert_eq!(
        (s.power(theirs), s.toughness(theirs)),
        (Some(1), Some(1)),
        "three permanent cards, the instant doesn't count"
    );
}

/// Dead Weight: -2/-2 on the enchanted creature.
#[test]
fn dead_weight_gives_minus_two_minus_two() {
    let s = Scenario::new()
        .hand(P0, &[DEAD_WEIGHT])
        .battlefield(P1, &[SERRA_ANGEL, MIND_STONE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEAD_WEIGHT,
            vec![Target::Object(stone)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEAD_WEIGHT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
}

/// Deathcap Marionette: deathtouch; you may mill two when it enters.
#[test]
fn deathcap_marionette_may_mill_two() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[DEATHCAP_MARIONETTE])
            .library(P0, &[FOREST, ISLAND, SHOCK])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = setup();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DEATHCAP_MARIONETTE,
        vec![],
        Payment::from_pool(),
    )));
    let marionette = s.find_on_battlefield(P0, &DEATHCAP_MARIONETTE).unwrap();
    assert!(s.has_keyword(marionette, Keyword::Deathtouch));
    let yes = option(&s, P0, 1);
    assert_eq!(yes.player(P0).graveyard.len(), 2);
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).graveyard.len(), 0);
}

/// Deep-Cavern Bat: look at an opponent's hand and exile a nonland card
/// from it until the Bat leaves.
#[test]
fn deep_cavern_bat_holds_a_card_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[DEEP_CAVERN_BAT, LIGHTNING_BOLT])
        .hand(P1, &[FOREST, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEEP_CAVERN_BAT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "nonland only"
    );
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P1, &SHOCK).is_none());
    assert_eq!(s.exile.len(), 1);
    let bat = s.find_on_battlefield(P0, &DEEP_CAVERN_BAT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bat)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &SHOCK).is_some(), "it came back");
    assert!(s.exile.is_empty());
}

/// Defossilize: returns a creature card, which explores twice.
#[test]
fn defossilize_returns_a_creature_that_explores_twice() {
    let s = Scenario::new()
        .hand(P0, &[DEFOSSILIZE])
        .graveyard(P0, &[BEAR_CUB, SHOCK])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Black, 5)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEFOSSILIZE,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEFOSSILIZE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    // First explore: a land to hand; second: a nonland, a counter, and the
    // card stays on top.
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = choose(&s, P0, vec![]);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}

/// Echo of Dusk: with four permanent cards in your graveyard, +1/+1 and
/// lifelink.
#[test]
fn echo_of_dusk_grows_with_descend() {
    for (cards, power, lifelink) in [
        (vec![GRIZZLY_BEARS; 3], 2, false),
        (vec![GRIZZLY_BEARS; 4], 3, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[ECHO_OF_DUSK])
            .graveyard(P0, &cards)
            .build();
        let echo = s.find_on_battlefield(P0, &ECHO_OF_DUSK).unwrap();
        assert_eq!(s.power(echo), Some(power));
        assert_eq!(s.has_keyword(echo, Keyword::Lifelink), lifelink);
    }
}

/// Fanatical Offering: sacrifice an artifact or creature as a cost; draw
/// two and make a Map.
#[test]
fn fanatical_offering_draws_two_and_makes_a_map() {
    let s = Scenario::new()
        .hand(P0, &[FANATICAL_OFFERING])
        .battlefield(P0, &[MIND_STONE])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    assert!(
        try_cast(&s, P0, &FANATICAL_OFFERING, vec![], Payment::from_pool()).is_err(),
        "a sacrifice is required"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FANATICAL_OFFERING,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(stone)],
            ..Payment::from_pool()
        },
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_on_battlefield_named(P0, "Map Token").is_some());
}

/// Fungal Fortitude: flash, +2/+0; when the enchanted creature dies it
/// returns tapped under its owner's control.
#[test]
fn fungal_fortitude_returns_the_creature_tapped_for_its_owner() {
    let s = Scenario::new()
        .hand(P0, &[FUNGAL_FORTITUDE, LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FUNGAL_FORTITUDE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(back).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &FUNGAL_FORTITUDE).is_some());
}

/// Gargantuan Leech costs {1} less for each Cave you control and each Cave
/// card in your graveyard (not an opponent's).
#[test]
fn gargantuan_leech_costs_less_for_caves() {
    let s = Scenario::new()
        .hand(P0, &[GARGANTUAN_LEECH])
        .battlefield(P0, &[SECRET_TUNNEL])
        .battlefield(P1, &[SECRET_TUNNEL])
        .graveyard(P0, &[SECRET_TUNNEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    assert!(
        try_cast(&s, P0, &GARGANTUAN_LEECH, vec![], Payment::from_pool()).is_err(),
        "{{5}}{{B}} needs six"
    );
    let s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GARGANTUAN_LEECH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GARGANTUAN_LEECH).is_some());
}

/// Grasping Shadows: a creature attacking alone gets deathtouch and
/// lifelink; the third dread counter transforms it into Shadows' Lair.
#[test]
fn grasping_shadows_counts_dread_and_transforms() {
    let setup = |counters: u32| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(
                P0,
                &[GRASPING_SHADOWS_SHADOWS_LAIR, BEAR_CUB, GRIZZLY_BEARS],
            )
            .counters(
                P0,
                &GRASPING_SHADOWS_SHADOWS_LAIR,
                CounterKind::Named("dread".into()),
                counters,
            )
            .build()
    };
    let s = setup(1);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let shadows = s
        .find_on_battlefield(P0, &GRASPING_SHADOWS_SHADOWS_LAIR)
        .unwrap();
    // Two attackers: no trigger.
    let two = attack(&s, P0, &[cub, bears], P1);
    assert!(two.stack.is_empty());
    // Alone: deathtouch and lifelink, and a counter (two, not three yet).
    let s2 = resolve_top(&attack(&s, P0, &[cub], P1));
    assert!(s2.has_keyword(cub, Keyword::Deathtouch));
    assert!(s2.has_keyword(cub, Keyword::Lifelink));
    assert!(s2.object(shadows).is_some());
    assert!(s2.find_on_battlefield_named(P0, "Shadows' Lair").is_none());
    // The third counter transforms it.
    let s = setup(2);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[cub], P1));
    on_bf(&s, P0, "Shadows' Lair");

    // The Lair: {B}, {T}, remove a dread counter: draw and lose 1 life.
    let s = Scenario::new()
        .battlefield_transformed(P0, &[GRASPING_SHADOWS_SHADOWS_LAIR])
        .counters(
            P0,
            &GRASPING_SHADOWS_SHADOWS_LAIR,
            CounterKind::Named("dread".into()),
            1,
        )
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let lair = on_bf(&s, P0, "Shadows' Lair");
    let index = ability_index(&s, lair, "draw a card");
    let s = resolve_top(&activate(&s, P0, lair, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 19);
}

fn on_bf(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

/// Greedy Freebooter: when it dies, scry 1 and a Treasure.
#[test]
fn greedy_freebooter_scries_and_makes_a_treasure_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[GREEDY_FREEBOOTER])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let freebooter = s.find_on_battlefield(P0, &GREEDY_FREEBOOTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(freebooter)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    on_bf(&s, P0, "Treasure Token");
}

/// Join the Dead: -5/-5, or -10/-10 with four permanent cards in your
/// graveyard.
#[test]
fn join_the_dead_is_bigger_with_descend() {
    let setup = |graveyard: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[JOIN_THE_DEAD])
            .graveyard(P0, graveyard)
            .battlefield(P1, &[RAMPAGING_SPIKETAIL])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let spiketail = |s: &GameState| s.find_on_battlefield(P1, &RAMPAGING_SPIKETAIL);
    let s = setup(&[GRIZZLY_BEARS; 3]);
    let target = spiketail(&s).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JOIN_THE_DEAD,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ));
    assert_eq!(
        (s.power(target), s.toughness(target)),
        (Some(0), Some(1)),
        "-5/-5 only"
    );
    let s = setup(&[GRIZZLY_BEARS; 4]);
    let target = spiketail(&s).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JOIN_THE_DEAD,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ));
    assert!(spiketail(&s).is_none(), "-10/-10 kills the 5/6");
}

/// Malicious Eclipse: all creatures get -2/-2; an opponent's creature that
/// would die this turn is exiled instead (including one that arrives later).
#[test]
fn malicious_eclipse_exiles_opponents_dying_creatures() {
    let s = Scenario::new()
        .hand(P0, &[MALICIOUS_ECLIPSE])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MALICIOUS_ECLIPSE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert_eq!(s.exile.len(), 1, "their Bear Cub is exiled");
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));
}

/// Mephitic Draught: draw and lose 1 life when it enters and when it goes
/// to the graveyard from the battlefield.
#[test]
fn mephitic_draught_draws_twice() {
    let s = Scenario::new()
        .hand(P0, &[MEPHITIC_DRAUGHT, DISENCHANT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MEPHITIC_DRAUGHT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 19);
    let draught = s.find_on_battlefield(P0, &MEPHITIC_DRAUGHT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(draught)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Preacher of the Schism: a Vampire when it attacks the player with the
/// most life (or tied), and a card when you have the most life (or tied).
#[test]
fn preacher_of_the_schism_checks_who_has_the_most_life() {
    let run = |p0: i32, p1: i32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[PREACHER_OF_THE_SCHISM])
            .life(P0, p0)
            .life(P1, p1)
            .library(P0, &[FOREST, ISLAND])
            .build();
        let preacher = s.find_on_battlefield(P0, &PREACHER_OF_THE_SCHISM).unwrap();
        let mut s = attack(&s, P0, &[preacher], P1);
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        let vampires = s
            .permanents()
            .filter(|o| o.card.name == "Vampire Token" && o.controller == P0)
            .count();
        (vampires, s.player(P0).hand.len(), s.player(P0).life)
    };
    assert_eq!(run(20, 25), (1, 0, 20), "they have more");
    assert_eq!(run(25, 20), (0, 1, 24), "you have more");
    assert_eq!(run(20, 20), (1, 1, 19), "tied: both");
}

/// Queen's Bay Paladin: returns a Vampire card from your graveyard with a
/// finality counter and you lose life equal to its mana value.
#[test]
fn queens_bay_paladin_returns_a_vampire() {
    let s = Scenario::new()
        .hand(P0, &[QUEENS_BAY_PALADIN])
        .graveyard(P0, &[RUTHLESS_LAWBRINGER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let lawbringer = s.find_in_graveyard(P0, &RUTHLESS_LAWBRINGER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUEENS_BAY_PALADIN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a Vampire card"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lawbringer)]));
    let back = s.find_on_battlefield(P0, &RUTHLESS_LAWBRINGER).unwrap();
    assert!(
        s.object(back)
            .unwrap()
            .counters
            .get(&CounterKind::finality())
            .is_some_and(|n| *n == 1)
    );
    assert_eq!(s.player(P0).life, 17);

    // With Grafdigger's Cage the card stays in the graveyard, and you still
    // lose life equal to its mana value.
    let s = Scenario::new()
        .hand(P0, &[QUEENS_BAY_PALADIN])
        .graveyard(P0, &[RUTHLESS_LAWBRINGER])
        .battlefield(P1, &[GRAFDIGGERS_CAGE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let lawbringer = s.find_in_graveyard(P0, &RUTHLESS_LAWBRINGER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUEENS_BAY_PALADIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lawbringer)]));
    assert!(s.find_in_graveyard(P0, &RUTHLESS_LAWBRINGER).is_some());
    assert_eq!(s.player(P0).life, 17);
}

/// Rampaging Spiketail: +2/+0 and indestructible for a creature you
/// control; swampcycling {2}.
#[test]
fn rampaging_spiketail_pumps_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[RAMPAGING_SPIKETAIL])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 6)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAMPAGING_SPIKETAIL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.power(cub), Some(4));
    assert!(s.has_keyword(cub, Keyword::Indestructible));

    let s = Scenario::new()
        .hand(P0, &[RAMPAGING_SPIKETAIL])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &RAMPAGING_SPIKETAIL).unwrap();
    let index = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

/// Ray of Ruin exiles a creature, a Vehicle or a nonbasic land, then scries
/// 1; a basic land isn't a target.
#[test]
fn ray_of_ruin_exiles_creature_vehicle_or_nonbasic_land() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[RAY_OF_RUIN])
            .battlefield(
                P1,
                &[
                    GRIZZLY_BEARS,
                    TANGLE_TUMBLER,
                    SECRET_TUNNEL,
                    FOREST,
                    MIND_STONE,
                ],
            )
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let s = setup();
    for (card, ok) in [
        (GRIZZLY_BEARS, true),
        (TANGLE_TUMBLER, true),
        (SECRET_TUNNEL, true),
        (FOREST, false),
        (MIND_STONE, false),
    ] {
        let id = s.find_on_battlefield(P1, &card).unwrap();
        let result = try_cast(
            &s,
            P0,
            &RAY_OF_RUIN,
            vec![Target::Object(id)],
            Payment::from_pool(),
        );
        assert_eq!(result.is_ok(), ok, "{card}");
    }
    let tunnel = s.find_on_battlefield(P1, &SECRET_TUNNEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAY_OF_RUIN,
        vec![Target::Object(tunnel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SECRET_TUNNEL).is_none());
    assert_eq!(s.exile.len(), 1);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Screaming Phantom: a flier that mills a card when it attacks.
#[test]
fn screaming_phantom_mills_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCREAMING_PHANTOM])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let phantom = s.find_on_battlefield(P0, &SCREAMING_PHANTOM).unwrap();
    assert!(s.has_keyword(phantom, Keyword::Flying));
    let s = resolve_top(&attack(&s, P0, &[phantom], P1));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Skullcap Snail: the targeted opponent chooses the card they exile.
#[test]
fn skullcap_snail_has_the_opponent_exile_a_card() {
    let s = Scenario::new()
        .hand(P0, &[SKULLCAP_SNAIL])
        .hand(P1, &[FOREST, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &SKULLCAP_SNAIL, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_in_hand(P1, &FOREST).is_none());
    assert!(s.find_in_hand(P1, &SHOCK).is_some());
    assert_eq!(s.exile.len(), 1);
}

/// Soulcoil Viper: {B}, {T}, sacrifice: return a creature card from your
/// graveyard with a finality counter, at sorcery speed.
#[test]
fn soulcoil_viper_reanimates_with_a_finality_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULCOIL_VIPER])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let viper = s.find_on_battlefield(P0, &SOULCOIL_VIPER).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, viper, "finality");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            viper,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let back = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(
        s.object(back)
            .unwrap()
            .counters
            .get(&CounterKind::finality())
            .is_some_and(|n| *n == 1)
    );
    assert!(s.find_in_graveyard(P0, &SOULCOIL_VIPER).is_some());

    // Not at instant speed: in the end step it can't be activated.
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[SOULCOIL_VIPER])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let viper = s.find_on_battlefield(P0, &SOULCOIL_VIPER).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        activate(
            &s,
            P0,
            viper,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Souls of the Lost: cast by discarding a card or sacrificing a permanent;
/// its size is the permanent cards in your graveyard.
#[test]
fn souls_of_the_lost_costs_a_card_or_a_permanent() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[SOULS_OF_THE_LOST, GRIZZLY_BEARS])
            .battlefield(P0, &[MIND_STONE])
            .graveyard(P0, &[SOL_RING])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = setup();
    assert!(
        try_cast(&s, P0, &SOULS_OF_THE_LOST, vec![], Payment::from_pool()).is_err(),
        "an additional cost is required"
    );
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOULS_OF_THE_LOST,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(bears)],
            ..Payment::from_pool()
        },
    ));
    let souls = s.find_on_battlefield(P0, &SOULS_OF_THE_LOST).unwrap();
    assert_eq!(
        (s.power(souls), s.toughness(souls)),
        (Some(2), Some(3)),
        "the Sol Ring and the discarded Bears"
    );
    let s = setup();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOULS_OF_THE_LOST,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(stone)],
            ..Payment::from_pool()
        },
    ));
    let souls = s.find_on_battlefield(P0, &SOULS_OF_THE_LOST).unwrap();
    assert_eq!((s.power(souls), s.toughness(souls)), (Some(2), Some(3)));
}

/// Starving Revenant: surveil 2, then draw and lose 3 life for each card
/// left on top; with eight permanent cards, each draw drains 1.
#[test]
fn starving_revenant_draws_for_each_card_kept_on_top() {
    let setup = |library: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[STARVING_REVENANT])
            .library(P0, library)
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let enter = |s: &GameState| {
        resolve_top(&resolve_top(&cast(
            s,
            P0,
            &STARVING_REVENANT,
            vec![],
            Payment::from_pool(),
        )))
    };
    // Both stay: two cards, 6 life.
    let s = keep_all(&enter(&setup(&[FOREST, ISLAND, SHOCK])));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 14);
    // One goes to the graveyard: one card, 3 life.
    let s = enter(&setup(&[FOREST, ISLAND, SHOCK]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 17);
    // Both: nothing.
    let s = enter(&setup(&[FOREST, ISLAND, SHOCK]));
    let two: Vec<ObjectId> = s.player(P0).library.iter().take(2).copied().collect();
    let s = choose(&s, P0, two);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).life, 20);
    // A one-card library: only one card can be put on top.
    let s = keep_all(&enter(&setup(&[FOREST])));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 17);
    // ... and put into the graveyard: nothing kept, nothing drawn.
    let s = enter(&setup(&[FOREST]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).life, 20);
    // An empty library: nothing looked at, so no draw (and no loss).
    let s = enter(&setup(&[]));
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).life, 20);
    assert!(!s.is_finished());
}

/// Starving Revenant's descent trigger: each draw drains an opponent while
/// eight or more permanent cards are in your graveyard.
#[test]
fn starving_revenant_drains_on_draws_with_descend_eight() {
    let run = |n: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[STARVING_REVENANT])
            .graveyard(P0, &vec![GRIZZLY_BEARS; n])
            .hand(P0, &[ANCESTRAL_REMINISCENCE])
            .library(P0, &[FOREST, ISLAND, SHOCK])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ANCESTRAL_REMINISCENCE,
            vec![],
            Payment::from_pool(),
        ));
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let mut s = choose(&s, P0, vec![forest]);
        loop {
            if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
                s = choose_targets(&s, P0, vec![Target::Player(P1)]);
            } else if s.pending.is_none() && !s.stack.is_empty() {
                s = resolve_top(&s);
            } else {
                break;
            }
        }
        (s.player(P0).life, s.player(P1).life)
    };
    assert_eq!(run(8), (23, 17), "three draws, three drains");
    assert_eq!(run(7), (20, 20));
}

/// Stinging Cave Crawler: deathtouch; with four permanent cards in your
/// graveyard, attacking draws a card and costs 1 life.
#[test]
fn stinging_cave_crawler_draws_when_it_attacks_with_descend() {
    let run = |n: usize| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[STINGING_CAVE_CRAWLER])
            .graveyard(P0, &vec![GRIZZLY_BEARS; n])
            .library(P0, &[FOREST])
            .build();
        let crawler = s.find_on_battlefield(P0, &STINGING_CAVE_CRAWLER).unwrap();
        assert!(s.has_keyword(crawler, Keyword::Deathtouch));
        let s = attack(&s, P0, &[crawler], P1);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        (s.player(P0).hand.len(), s.player(P0).life)
    };
    assert_eq!(run(4), (1, 19));
    assert_eq!(run(3), (0, 20));
}

/// Synapse Necromage: two Fungus tokens that can't block when it dies.
#[test]
fn synapse_necromage_leaves_two_fungi() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[SYNAPSE_NECROMAGE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mage = s.find_on_battlefield(P0, &SYNAPSE_NECROMAGE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(mage)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let fungi: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Fungus Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(fungi.len(), 2);
    assert_eq!(
        (s.power(fungi[0]), s.toughness(fungi[0])),
        (Some(1), Some(1))
    );
}

/// Terror Tide: all creatures get -X/-X, X the permanent cards in your
/// graveyard.
#[test]
fn terror_tide_shrinks_every_creature() {
    let s = Scenario::new()
        .hand(P0, &[TERROR_TIDE])
        .graveyard(P0, &[SOL_RING, MIND_STONE, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &TERROR_TIDE, vec![], Payment::from_pool()));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Vito's Inquisitor: sacrifice another creature or artifact for a +1/+1
/// counter and menace.
#[test]
fn vitos_inquisitor_grows_by_sacrificing() {
    let s = Scenario::new()
        .battlefield(P0, &[VITOS_INQUISITOR, MIND_STONE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let inquisitor = s.find_on_battlefield(P0, &VITOS_INQUISITOR).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let index = ability_index(&s, inquisitor, "menace");
    let go = |sacrificed: ObjectId| {
        activate(
            &s,
            P0,
            inquisitor,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sacrificed)],
                ..Payment::from_pool()
            },
        )
    };
    assert!(go(inquisitor).is_err());
    let s = resolve_top(&go(stone).unwrap());
    assert_eq!(s.power(inquisitor), Some(4));
    assert!(s.has_keyword(inquisitor, Keyword::Menace));
}

/// Tarrian's Journal: "{T}, Sacrifice another artifact or creature: Draw a
/// card. Activate only as a sorcery." and "{2}, {T}, Discard your hand:
/// Transform Tarrian's Journal."
#[test]
fn tarrians_journal_draws_and_transforms() {
    let s = Scenario::new()
        .battlefield(P0, &[TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ, BEAR_CUB])
        .hand(P0, &[FOREST, SHOCK])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let journal = s
        .find_on_battlefield(P0, &TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let draw = ability_index(&s, journal, "Draw a card");
    let sacrifice = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, journal, draw, vec![], sacrifice(journal)).is_err(),
        "another artifact or creature"
    );
    let drawn = resolve_top(&activate(&s, P0, journal, draw, vec![], sacrifice(cub)).unwrap());
    assert_eq!(drawn.player(P0).hand.len(), 3);
    assert!(drawn.find_in_graveyard(P0, &BEAR_CUB).is_some());

    let transform = ability_index(&s, journal, "Transform");
    let s =
        resolve_top(&activate(&s, P0, journal, transform, vec![], Payment::from_pool()).unwrap());
    assert!(s.player(P0).hand.is_empty(), "discarded the hand");
    let tomb = s
        .find_on_battlefield_named(P0, "The Tomb of Aclazotz")
        .expect("transformed");
    assert!(
        s.characteristics(tomb)
            .is_some_and(|c| c.has_type(CardType::Land) && c.has_subtype("Cave"))
    );
}

/// The Tomb of Aclazotz: "{T}: You may cast a creature spell from your
/// graveyard this turn. If you do, it enters with a finality counter on it
/// and is a Vampire in addition to its other types." One creature spell,
/// which stays a Vampire; a creature with a finality counter that would
/// die is exiled.
#[test]
fn the_tomb_of_aclazotz_casts_a_vampire_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ])
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .battlefield(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let tomb = s
        .find_on_battlefield_named(P0, "The Tomb of Aclazotz")
        .unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err());
    let i = ability_index(&s, tomb, "You may cast");
    let s = resolve_top(&activate(&s, P0, tomb, i, vec![], Payment::default()).unwrap());
    let s = cast_from(&s, P0, cub, vec![], Payment::from_pool()).unwrap();
    assert!(
        cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err(),
        "a creature spell: one"
    );
    let s = resolve_top(&s);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(cub).unwrap().counter(&CounterKind::finality()), 1);
    let vampire_bear = |s: &GameState| {
        s.characteristics(cub)
            .is_some_and(|c| c.has_subtype("Vampire") && c.has_subtype("Bear"))
    };
    assert!(vampire_bear(&s));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority == Some(P1));
    assert!(vampire_bear(&s), "for as long as it stays");
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Bear Cub"),
        "finality: exiled instead"
    );
}

/// The life lost is the mana value of the card in the graveyard, not of what
/// it entered as a copy of.
#[test]
fn queens_bay_paladin_costs_the_mana_value_of_the_card_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[QUEENS_BAY_PALADIN])
        .graveyard(P0, &[RUTHLESS_LAWBRINGER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUEENS_BAY_PALADIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = match s.pending {
        Some(_) => {
            let card = s.find_in_graveyard(P0, &RUTHLESS_LAWBRINGER).unwrap();
            choose_targets(&s, P0, vec![Target::Object(card)])
        }
        None => s,
    };
    let s = Scenario::new()
        .battlefield(P0, &[ESSENCE_OF_THE_WILD])
        .add_to(&s);
    let s = resolve_stack(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &ESSENCE_OF_THE_WILD).len(), 2);
    assert_eq!(s.player(P0).life, 17);
}

/// The Tomb of Aclazotz: the creature spell cast this way is a Vampire on
/// the stack already, as Edgar Markov's ability asks.
#[test]
fn the_tomb_of_aclazotz_makes_the_spell_a_vampire() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ])
        .battlefield(P0, &[EDGAR_MARKOV, FOREST, FOREST])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let tomb = bf(&s, P0, &TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ);
    let i = ability_index(&s, tomb, "You may cast");
    let s = resolve_stack(&activate(&s, P0, tomb, i, vec![], Payment::default()).unwrap());
    let bear = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(&s, P0, bear, vec![], Payment::tap(&forests)).unwrap();
    assert_eq!(s.stack.len(), 2, "Edgar's ability is over the spell");
    let s = resolve_stack(&s);
    let bear = s.characteristics_arc(bf(&s, P0, &GRIZZLY_BEARS)).unwrap();
    assert!(bear.has_subtype("Vampire") && bear.has_subtype("Bear"));
}
