//! Shadows over Innistrad, blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// P0's next upkeep (turn 3) with its trigger on the stack.
fn to_p0_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    })
}

/// Discards `card` (from P0's hand) with the test discarder; it lands in
/// exile with its madness trigger on the stack.
fn discard_to_madness(s: &GameState, card: &OracleId) -> GameState {
    let c = s.find_in_hand(P0, card).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    activate(
        s,
        P0,
        d,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(c)],
            ..Payment::default()
        },
    )
    .unwrap()
}

/// The objects among `zone` that are copies of `card`.
fn copies(s: &GameState, zone: &[ObjectId], card: &OracleId) -> Vec<ObjectId> {
    zone.iter()
        .copied()
        .filter(|id| s.objects[id].card.oracle_id.as_ref() == Some(card))
        .collect()
}

// ----- Aberrant Researcher -----

/// Aberrant Researcher: an instant or sorcery milled transforms it; a
/// creature card doesn't.
#[test]
fn aberrant_researcher_transforms_only_when_an_instant_or_sorcery_is_milled() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[ABERRANT_RESEARCHER_PERFECTED_FORM])
            .library(P0, &[top, FOREST, FOREST])
            .unknown_library(P0, 30)
            .unknown_library(P1, 30)
            .build()
    };
    let s = build(GIANT_GROWTH);
    let r = s
        .find_on_battlefield(P0, &ABERRANT_RESEARCHER_PERFECTED_FORM)
        .unwrap();
    let s = settle(&to_p0_upkeep(&s));
    assert_eq!(face_name(&s, r), "Perfected Form");
    assert_eq!((s.power(r), s.toughness(r)), (Some(5), Some(4)));
    assert!(s.has_keyword(r, Keyword::Flying));

    let s = build(BEAR_CUB);
    let r = s
        .find_on_battlefield(P0, &ABERRANT_RESEARCHER_PERFECTED_FORM)
        .unwrap();
    let s = settle(&to_p0_upkeep(&s));
    assert_eq!(face_name(&s, r), "Aberrant Researcher");
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Broken Concentration -----

/// Broken Concentration: counters target spell.
#[test]
fn broken_concentration_counters_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, BROKEN_CONCENTRATION])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let growth = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &BROKEN_CONCENTRATION,
        vec![Target::Object(growth)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(2));
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
}

// ----- Compelling Deterrence -----

/// Compelling Deterrence: the owner discards only if you control a Zombie,
/// checked after the bounce (bouncing your only Zombie discards nothing).
#[test]
fn compelling_deterrence_discards_only_with_a_zombie() {
    let build = |zombie: bool| {
        let mut sc = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[COMPELLING_DETERRENCE])
            .mana(P0, ManaType::Blue, 2);
        if zombie {
            sc = sc.battlefield(P0, &[FORGOTTEN_CREATION]);
        }
        sc.build()
    };
    let s = build(true);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &COMPELLING_DETERRENCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "discarded"
    );

    let s = build(false);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &COMPELLING_DETERRENCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some(), "kept");

    // Bouncing your only Zombie: no Zombie left, no discard.
    let s = build(true);
    let zombie = s.find_on_battlefield(P0, &FORGOTTEN_CREATION).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &COMPELLING_DETERRENCE,
        vec![Target::Object(zombie)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FORGOTTEN_CREATION).is_some());

    // Lands aren't legal targets.
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[COMPELLING_DETERRENCE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &COMPELLING_DETERRENCE,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Daring Sleuth -----

/// Daring Sleuth: sacrificing a Clue transforms it; the back face
/// investigates on combat damage to a player.
#[test]
fn daring_sleuth_transforms_when_you_sacrifice_a_clue() {
    let s = Scenario::new()
        .battlefield(P0, &[DARING_SLEUTH_BEARER_OF_OVERWHELMING_TRUTHS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[JACES_SCRUTINY])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sleuth = s
        .find_on_battlefield(P0, &DARING_SLEUTH_BEARER_OF_OVERWHELMING_TRUTHS)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &JACES_SCRUTINY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(-2));
    let clue = s.find_on_battlefield(P0, &cards::token_ids::CLUE).unwrap();
    assert_eq!(face_name(&s, sleuth), "Daring Sleuth");
    let i = ability_index(&s, clue, "Sacrifice");
    let s = settle(&activate(&s, P0, clue, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, sleuth), "Bearer of Overwhelming Truths");
}

/// Bearer of Overwhelming Truths: investigates on combat damage to a
/// player.
#[test]
fn bearer_of_overwhelming_truths_investigates_on_combat_damage() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[DARING_SLEUTH_BEARER_OF_OVERWHELMING_TRUTHS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bearer = s
        .find_on_battlefield(P0, &DARING_SLEUTH_BEARER_OF_OVERWHELMING_TRUTHS)
        .unwrap();
    assert_eq!(face_name(&s, bearer), "Bearer of Overwhelming Truths");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bearer], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_on_battlefield(P0, &cards::token_ids::CLUE).is_some());
}

// ----- Deny Existence -----

/// Deny Existence: counters a creature spell and exiles it; other spells
/// aren't legal targets.
#[test]
fn deny_existence_exiles_a_countered_creature_spell() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, DENY_EXISTENCE, GIANT_GROWTH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let ok = settle(&cast(
        &s,
        P0,
        &DENY_EXISTENCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(ok.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(
        ok.exile
            .iter()
            .any(|id| ok.objects[id].card.oracle_id.as_ref() == Some(&GRIZZLY_BEARS))
    );
    assert!(ok.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());

    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let growth = spell_at(&s, 1);
    assert!(
        try_cast(
            &s,
            P0,
            &DENY_EXISTENCE,
            vec![Target::Object(growth)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Drownyard Explorers -----

#[test]
fn drownyard_explorers_investigates_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[DROWNYARD_EXPLORERS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &DROWNYARD_EXPLORERS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &DROWNYARD_EXPLORERS).is_some());
    assert!(s.find_on_battlefield(P0, &cards::token_ids::CLUE).is_some());
}

// ----- Drunau Corpse Trawler -----

/// Drunau Corpse Trawler: makes a Zombie; its ability targets Zombies only.
#[test]
fn drunau_corpse_trawler_makes_a_zombie_and_grants_deathtouch() {
    let s = Scenario::new()
        .hand(P0, &[DRUNAU_CORPSE_TRAWLER])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DRUNAU_CORPSE_TRAWLER,
        vec![],
        Payment::from_pool(),
    ));
    let trawler = s.find_on_battlefield(P0, &DRUNAU_CORPSE_TRAWLER).unwrap();
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(2), Some(2)));
    let i = ability_index(&s, trawler, "gains deathtouch");
    assert!(
        activate(
            &s,
            P0,
            trawler,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "a Bear isn't a Zombie"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            trawler,
            i,
            vec![Target::Object(zombie)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(zombie, Keyword::Deathtouch));
}

// ----- Engulf the Shore -----

/// Engulf the Shore: creatures with toughness at most the Islands you
/// control (only yours) go home, yours and theirs.
#[test]
fn engulf_the_shore_bounces_small_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ENGULF_THE_SHORE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BEAR_CUB, SERRA_ANGEL])
        .battlefield(
            P1,
            &[ISLAND, ISLAND, ISLAND, ISLAND, GRIZZLY_BEARS, SHIVAN_DRAGON],
        )
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ENGULF_THE_SHORE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    // Serra Angel (toughness 4) and Shivan Dragon (5) stay: three Islands.
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &SHIVAN_DRAGON).is_some());
}

// ----- Epiphany at the Drownyard -----

/// Epiphany at the Drownyard: reveals X+1 cards; the opponent picks the
/// pile that goes to your hand.
#[test]
fn epiphany_at_the_drownyard_separates_x_plus_one_cards() {
    let s = Scenario::new()
        .hand(P0, &[EPIPHANY_AT_THE_DROWNYARD])
        .library(P0, &[FOREST, ISLAND, MURDER, SHOCK, PLAINS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &EPIPHANY_AT_THE_DROWNYARD,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let looked = match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice:
                EffectChoice::SeparatePiles {
                    cards, chooser: P1, ..
                },
            ..
        }) => cards.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(looked.len(), 3);
    let s = choose(&s, P0, looked[..1].to_vec());
    let s = option(&s, P1, 1);
    assert_eq!(s.player(P0).hand.len(), 2, "the two-card pile");
    // The other pile and Epiphany itself.
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

// ----- Essence Flux -----

/// Essence Flux: a Spirit comes back with a +1/+1 counter, another
/// creature without; only your creatures are legal targets.
#[test]
fn essence_flux_blinks_and_counters_spirits() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[NIBLIS_OF_DUSK, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[ESSENCE_FLUX, ESSENCE_FLUX])
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    let s = build();
    let niblis = s.find_on_battlefield(P0, &NIBLIS_OF_DUSK).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ESSENCE_FLUX,
        vec![Target::Object(niblis)],
        Payment::from_pool(),
    ));
    let niblis = s.find_on_battlefield(P0, &NIBLIS_OF_DUSK).unwrap();
    assert_eq!(
        s.object(niblis)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ESSENCE_FLUX,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
    let s = build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ESSENCE_FLUX,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Fleeting Memories -----

/// Fleeting Memories: investigates on entering; sacrificing a Clue mills
/// the target player three.
#[test]
fn fleeting_memories_mills_when_you_sacrifice_a_clue() {
    let s = Scenario::new()
        .hand(P0, &[FLEETING_MEMORIES])
        .library(P0, &[FOREST, FOREST])
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &FLEETING_MEMORIES,
        vec![],
        Payment::from_pool(),
    ));
    let clue = s.find_on_battlefield(P0, &cards::token_ids::CLUE).unwrap();
    let before = s.player(P1).graveyard.len();
    let i = ability_index(&s, clue, "Sacrifice");
    let s = activate(&s, P0, clue, i, vec![], Payment::from_pool()).unwrap();
    // The trigger asks for its target.
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P1).graveyard.len(), before + 3);
}

// ----- Forgotten Creation -----

/// Forgotten Creation: at upkeep you may discard your hand and draw that
/// many.
#[test]
fn forgotten_creation_may_cycle_its_hand() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[FORGOTTEN_CREATION])
            .hand(P0, &[SHOCK, MURDER, PLAINS])
            .library(P0, &[FOREST, FOREST, FOREST, ISLAND])
            .unknown_library(P0, 30)
            .unknown_library(P1, 30)
            .build()
    };
    let s = settle(&to_p0_upkeep(&build()));
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &SHOCK).is_none());

    let s = settle(&to_p0_upkeep(&build()));
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

// ----- Furtive Homunculus -----

/// Furtive Homunculus: skulk, can't be blocked by greater power.
#[test]
fn furtive_homunculus_has_skulk() {
    let s = Scenario::new()
        .battlefield(P0, &[FURTIVE_HOMUNCULUS])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let h = s.find_on_battlefield(P0, &FURTIVE_HOMUNCULUS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[h], P1);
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
                    attacker: h
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Equal power can block.
    apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: cub,
                attacker: h,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .expect("a 2-power creature can block it");
}

// ----- Geralf's Masterpiece -----

/// Geralf's Masterpiece: -1/-1 per card in hand; returns tapped from the
/// graveyard for {3}{U} and three discards.
#[test]
fn geralfs_masterpiece_shrinks_and_recurs() {
    let s = Scenario::new()
        .battlefield(P0, &[GERALFS_MASTERPIECE])
        .hand(P0, &[SHOCK, MURDER])
        .build();
    let m = s.find_on_battlefield(P0, &GERALFS_MASTERPIECE).unwrap();
    assert_eq!((s.power(m), s.toughness(m)), (Some(5), Some(5)));

    let s = Scenario::new()
        .graveyard(P0, &[GERALFS_MASTERPIECE])
        .hand(P0, &[SHOCK, MURDER, PLAINS, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let m = s.find_in_graveyard(P0, &GERALFS_MASTERPIECE).unwrap();
    let i = ability_index(&s, m, "Return this card");
    let hand: Vec<_> = [SHOCK, MURDER, PLAINS]
        .iter()
        .map(|c| s.find_in_hand(P0, c).unwrap())
        .collect();
    let s = settle(
        &activate(
            &s,
            P0,
            m,
            i,
            vec![],
            Payment {
                additional: hand.iter().map(|c| AdditionalCost::Discard(*c)).collect(),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let m = s.find_on_battlefield(P0, &GERALFS_MASTERPIECE).unwrap();
    assert!(s.object(m).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Ghostly Wings -----

/// Ghostly Wings: +1/+1 and flying; discarding returns the creature.
#[test]
fn ghostly_wings_buffs_and_bounces_for_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GHOSTLY_WINGS, P0, &BEAR_CUB)
        .hand(P0, &[SHOCK])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wings = s.find_on_battlefield(P0, &GHOSTLY_WINGS).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Flying));
    let i = ability_index(&s, wings, "Return enchanted creature");
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = settle(
        &activate(
            &s,
            P0,
            wings,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(shock)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_on_battlefield(P0, &GHOSTLY_WINGS).is_none());
}

// ----- Gone Missing -----

/// Gone Missing: puts any permanent on top of its owner's library and
/// investigates.
#[test]
fn gone_missing_tucks_a_permanent_and_investigates() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[GONE_MISSING])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &GONE_MISSING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(find_in_library(&s, P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).library.len(), 6);
    assert!(s.find_on_battlefield(P0, &cards::token_ids::CLUE).is_some());
}

// ----- Invasive Surgery -----

/// Invasive Surgery: counters a sorcery spell; with delirium also exiles
/// every card with that name from the controller's graveyard, hand and
/// library. The countered spell itself counts toward delirium.
#[test]
fn invasive_surgery_counters_a_sorcery_and_purges_with_delirium() {
    let build = |graveyard: &[OracleId]| {
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[GONE_MISSING, GONE_MISSING])
            .library(P1, &[GONE_MISSING, FOREST])
            .hand(P0, &[INVASIVE_SURGERY])
            .graveyard(P0, graveyard)
            .active_player(P1)
            .mana(P1, ManaType::Blue, 5)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    // Delirium: creature, instant, land and artifact in your graveyard.
    let s = build(&[BEAR_CUB, GIANT_GROWTH, ISLAND, SPRINGLEAF_DRUM]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P1,
        &GONE_MISSING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let sorcery = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &INVASIVE_SURGERY,
        vec![Target::Object(sorcery)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let found = matches!(s.pending, Some(Decision::EffectChoice { .. }));
    assert!(found, "{:?}", s.pending);
    // Choose every copy: two in hand, one in library; the countered one is
    // in the graveyard.
    let mut all = copies(&s, &s.player(P1).hand, &GONE_MISSING);
    all.extend(copies(&s, &s.player(P1).graveyard, &GONE_MISSING));
    all.extend(find_in_library(&s, P1, &GONE_MISSING));
    let s = choose(&s, P0, all);
    assert_eq!(copies(&s, &s.player(P1).hand, &GONE_MISSING).len(), 0);
    assert!(s.find_in_graveyard(P1, &GONE_MISSING).is_none());
    assert!(find_in_library(&s, P1, &GONE_MISSING).is_none());
    assert_eq!(copies(&s, &s.exile, &GONE_MISSING).len(), 3);

    // Without delirium: only the counter.
    let s = build(&[BEAR_CUB]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P1,
        &GONE_MISSING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let sorcery = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &INVASIVE_SURGERY,
        vec![Target::Object(sorcery)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &GONE_MISSING).is_some());
    assert_eq!(copies(&s, &s.player(P1).hand, &GONE_MISSING).len(), 1);
}

// ----- Jace, Unraveler of Secrets -----

/// Jace, Unraveler of Secrets: +1 scries then draws; -2 bounces a creature.
#[test]
fn jace_unraveler_plus_one_and_minus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_UNRAVELER_OF_SECRETS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .build();
    let j = s
        .find_on_battlefield(P0, &JACE_UNRAVELER_OF_SECRETS)
        .unwrap();
    let i = ability_index(&s, j, "Scry 1");
    let s1 = resolve_top(&activate(&s, P0, j, i, vec![], Payment::default()).unwrap());
    let s1 = keep_all(&s1);
    assert!(s1.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s1.object(j).unwrap().counter(&CounterKind::Loyalty), 6);

    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, j, "Return target creature");
    let s2 = settle(
        &activate(
            &s,
            P0,
            j,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s2.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s2.object(j).unwrap().counter(&CounterKind::Loyalty), 3);
}

/// Jace's emblem counters an opponent's first spell each turn only.
#[test]
fn jace_unraveler_emblem_counters_the_first_spell_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_UNRAVELER_OF_SECRETS])
        .counters(P0, &JACE_UNRAVELER_OF_SECRETS, CounterKind::Loyalty, 8)
        .battlefield(P1, &[FOREST, FOREST, BEAR_CUB])
        .hand(P1, &[GIANT_GROWTH, GIANT_GROWTH])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let j = s
        .find_on_battlefield(P0, &JACE_UNRAVELER_OF_SECRETS)
        .unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let i = ability_index(&s, j, "emblem");
    let s = settle(&activate(&s, P0, j, i, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| s.priority == Some(P1));
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::tap(&forests[..1]),
    );
    let s = settle(&s);
    assert_eq!(s.power(cub), Some(2), "countered");
    assert_eq!(s.player(P1).graveyard.len(), 1);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::tap(&forests[1..]),
    );
    let s = settle(&s);
    assert_eq!(s.power(cub), Some(5), "the second spell resolves");
}

// ----- Jace's Scrutiny -----

/// Jace's Scrutiny: -4/-0 until end of turn and a Clue.
#[test]
fn jaces_scrutiny_shrinks_and_investigates() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[JACES_SCRUTINY])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &JACES_SCRUTINY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(0), Some(4)));
    assert!(s.find_on_battlefield(P0, &cards::token_ids::CLUE).is_some());
}

// ----- Just the Wind -----

/// Just the Wind: bounces a creature; cast for its madness cost {U} when
/// discarded.
#[test]
fn just_the_wind_bounces_and_has_madness() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[JUST_THE_WIND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &JUST_THE_WIND,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());

    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[JUST_THE_WIND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = discard_to_madness(&s, &JUST_THE_WIND);
    let wind = exiled(&s, &JUST_THE_WIND);
    let s = resolve_top(&s);
    let s = cast_from(
        &s,
        P0,
        wind,
        vec![Target::Object(bears)],
        Payment {
            alternative: Some(AlternativeCost::Madness),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Lamplighter of Selhoff -----

/// Lamplighter of Selhoff: loots only when you control another Zombie.
#[test]
fn lamplighter_of_selhoff_loots_with_another_zombie() {
    let build = |zombie: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[LAMPLIGHTER_OF_SELHOFF, SHOCK])
            .library(P0, &[FOREST, ISLAND])
            .mana(P0, ManaType::Blue, 5);
        if zombie {
            sc = sc.battlefield(P0, &[FORGOTTEN_CREATION]);
        }
        sc.build()
    };
    let s = settle(&cast(
        &build(true),
        P0,
        &LAMPLIGHTER_OF_SELHOFF,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    // Hand: Shock + Forest; discard one.
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());

    let s = settle(&cast(
        &build(false),
        P0,
        &LAMPLIGHTER_OF_SELHOFF,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

// ----- Manic Scribe -----

/// Manic Scribe: mills each opponent three on entering; with delirium it
/// mills the opponent three more at each of their upkeeps.
#[test]
fn manic_scribe_mills_on_enter_and_on_delirium_upkeeps() {
    let s = Scenario::new()
        .hand(P0, &[MANIC_SCRIBE])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P1, 20)
        .unknown_library(P0, 20)
        .build();
    let s = settle(&cast(&s, P0, &MANIC_SCRIBE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).graveyard.len(), 3);

    let upkeep = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[MANIC_SCRIBE])
            .graveyard(P0, graveyard)
            .unknown_library(P1, 20)
            .unknown_library(P0, 20)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        settle(&s)
    };
    let s = upkeep(&[BEAR_CUB, GIANT_GROWTH, ISLAND, GONE_MISSING]);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    // Three types only: it never triggers.
    let s = advance_until(
        &Scenario::new()
            .battlefield(P0, &[MANIC_SCRIBE])
            .graveyard(P0, &[BEAR_CUB, GIANT_GROWTH, ISLAND])
            .unknown_library(P1, 20)
            .unknown_library(P0, 20)
            .build(),
        |s| s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some(),
    );
    assert!(s.stack.is_empty());
}

// ----- Nagging Thoughts -----

/// Nagging Thoughts: one of the top two to hand, the other to the
/// graveyard; madness {1}{U}.
#[test]
fn nagging_thoughts_keeps_one_of_two() {
    let s = Scenario::new()
        .hand(P0, &[NAGGING_THOUGHTS])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NAGGING_THOUGHTS,
        vec![],
        Payment::from_pool(),
    ));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(find_in_library(&s, P0, &PLAINS).is_some());

    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[NAGGING_THOUGHTS])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = discard_to_madness(&s, &NAGGING_THOUGHTS);
    let card = exiled(&s, &NAGGING_THOUGHTS);
    let s = resolve_top(&s);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Madness),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
}

// ----- Nephalia Moondrakes -----

/// Nephalia Moondrakes: flies; its enter trigger gives a creature flying;
/// from the graveyard it gives all your creatures flying (not later ones).
#[test]
fn nephalia_moondrakes_grants_flying() {
    let s = Scenario::new()
        .hand(P0, &[NEPHALIA_MOONDRAKES])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &NEPHALIA_MOONDRAKES, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(cub)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.has_keyword(cub, Keyword::Flying));

    let s = Scenario::new()
        .graveyard(P0, &[NEPHALIA_MOONDRAKES])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let moon = s.find_in_graveyard(P0, &NEPHALIA_MOONDRAKES).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, moon, "Creatures you control gain flying");
    let s = settle(&activate(&s, P0, moon, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(cub, Keyword::Flying));
    assert!(!s.has_keyword(bears, Keyword::Flying));
    assert!(s.find_in_graveyard(P0, &NEPHALIA_MOONDRAKES).is_none());
}

// ----- Niblis of Dusk -----

/// Niblis of Dusk: flying and prowess.
#[test]
fn niblis_of_dusk_has_flying_and_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[NIBLIS_OF_DUSK])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let n = s.find_on_battlefield(P0, &NIBLIS_OF_DUSK).unwrap();
    assert!(s.has_keyword(n, Keyword::Flying));
    let s2 = s.clone();
    let s2 = cast(
        &s2,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s2 = resolve_top(&s2);
    assert_eq!(s2.power(n), Some(3));
}

// ----- Rulings -----

/// Daring Sleuth: if its ability triggers twice before either resolves,
/// only the first to resolve transforms it (rule 701.27f).
#[test]
fn daring_sleuth_double_trigger_transforms_once() {
    let s = Scenario::new()
        .battlefield(P0, &[DARING_SLEUTH_BEARER_OF_OVERWHELMING_TRUTHS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[JACES_SCRUTINY, JACES_SCRUTINY])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let sleuth = s
        .find_on_battlefield(P0, &DARING_SLEUTH_BEARER_OF_OVERWHELMING_TRUTHS)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mut s = s;
    for _ in 0..2 {
        s = settle(&cast(
            &s,
            P0,
            &JACES_SCRUTINY,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
    }
    assert_eq!(face_name(&s, sleuth), "Daring Sleuth");
    let clues = s.find_all_on_battlefield(P0, &cards::token_ids::CLUE);
    let i = ability_index(&s, clues[0], "Sacrifice");
    let s = activate(&s, P0, clues[0], i, vec![], Payment::from_pool()).unwrap();
    let s = activate(&s, P0, clues[1], i, vec![], Payment::from_pool()).unwrap();
    assert!(s.stack.len() >= 4);
    let s = settle(&s);
    assert_eq!(face_name(&s, sleuth), "Bearer of Overwhelming Truths");
}

/// Ghostly Wings: if it leaves before its ability resolves, the creature it
/// enchanted immediately before is still returned.
#[test]
fn ghostly_wings_bounce_works_after_wings_leave() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GHOSTLY_WINGS, P0, &BEAR_CUB)
        .hand(P0, &[SHOCK, NATURALIZE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let wings = s.find_on_battlefield(P0, &GHOSTLY_WINGS).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let i = ability_index(&s, wings, "Return enchanted creature");
    let s = activate(
        &s,
        P0,
        wings,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(shock)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(wings)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GHOSTLY_WINGS).is_none());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Epiphany at the Drownyard with X=0 reveals one card; the opponent may
/// choose the empty pile.
#[test]
fn epiphany_at_the_drownyard_with_x_zero() {
    let s = Scenario::new()
        .hand(P0, &[EPIPHANY_AT_THE_DROWNYARD])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &EPIPHANY_AT_THE_DROWNYARD,
        vec![],
        0,
        Payment::from_pool(),
    ));
    let looked = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::SeparatePiles { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(looked.len(), 1);
    let s = choose(&s, P0, looked.clone());
    // Pile one holds the card, pile two is empty: the opponent takes the
    // empty one.
    let s = option(&s, P1, 1);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Jace's emblem: an uncounterable first spell isn't countered, and the
/// second spell that turn isn't either (it triggers on the first only).
#[test]
fn jace_unraveler_emblem_first_spell_uncounterable() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_UNRAVELER_OF_SECRETS, BEAR_CUB])
        .counters(P0, &JACE_UNRAVELER_OF_SECRETS, CounterKind::Loyalty, 8)
        .battlefield(
            P1,
            &[
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                FOREST,
                GRIZZLY_BEARS,
            ],
        )
        .hand(P1, &[CAUGHT_RED_HANDED, GIANT_GROWTH])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let j = s
        .find_on_battlefield(P0, &JACE_UNRAVELER_OF_SECRETS)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, j, "emblem");
    let s = settle(&activate(&s, P0, j, i, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| s.priority == Some(P1));
    let s = settle(&cast(
        &s,
        P1,
        &CAUGHT_RED_HANDED,
        vec![Target::Object(cub)],
        Payment::tap(&mountains),
    ));
    assert_eq!(s.object(cub).unwrap().controller, P1, "not countered");
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::tap(&[forest]),
    ));
    assert_eq!(s.power(bears), Some(5), "the second spell isn't countered");
}

/// Ongoing Investigation: unblocked combat damage investigates; the
/// activated ability exiles a creature card from your graveyard.
#[test]
fn ongoing_investigation_investigates() {
    let s = Scenario::new()
        .battlefield(P0, &[ONGOING_INVESTIGATION, BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &cards::token_ids::CLUE).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[ONGOING_INVESTIGATION])
        .graveyard(P0, &[BEAR_CUB, SHOCK])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let oi = s.find_on_battlefield(P0, &ONGOING_INVESTIGATION).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, oi, "Exile a creature card");
    let s = settle(
        &activate(
            &s,
            P0,
            oi,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(cub)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &cards::token_ids::CLUE).is_some());
    assert_eq!(s.player(P0).life, 22);
}

/// Pieces of the Puzzle: up to two instants and/or sorceries to hand, the
/// rest of the five to the graveyard.
#[test]
fn pieces_of_the_puzzle_takes_two_spells() {
    let s = Scenario::new()
        .hand(P0, &[PIECES_OF_THE_PUZZLE])
        .library(P0, &[GIANT_GROWTH, SHOCK, MURDER, FOREST, BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PIECES_OF_THE_PUZZLE,
        vec![],
        Payment::from_pool(),
    ));
    let a = find_in_library(&s, P0, &GIANT_GROWTH).unwrap();
    let b = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![a, b]);
    assert!(s.find_in_hand(P0, &GIANT_GROWTH).is_some());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &MURDER).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Pore Over the Pages: draw three, untap up to two lands, discard a card.
#[test]
fn pore_over_the_pages_draws_untaps_and_discards() {
    let s = Scenario::new()
        .hand(P0, &[PORE_OVER_THE_PAGES])
        .battlefield_tapped(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P0, &[FOREST, SHOCK, MURDER, PLAINS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &PORE_OVER_THE_PAGES,
        vec![],
        Payment::from_pool(),
    ));
    // The untap choice comes first (two of the tapped Islands), then the
    // discard.
    for _ in 0..3 {
        if s.pending.is_none() {
            break;
        }
        let tapped: Vec<_> = s
            .find_all_on_battlefield(P0, &ISLAND)
            .into_iter()
            .filter(|l| s.object(*l).unwrap().tapped)
            .collect();
        let pick = if tapped.len() == 3 {
            tapped[..2].to_vec()
        } else {
            vec![s.player(P0).hand[0]]
        };
        s = choose(&s, P0, pick);
    }
    let untapped = s
        .find_all_on_battlefield(P0, &ISLAND)
        .iter()
        .filter(|l| !s.object(**l).unwrap().tapped)
        .count();
    assert_eq!(untapped, 2);
    assert_eq!(s.player(P0).hand.len(), 2, "drew three, discarded one");
}

/// Pore Over the Pages: "untap up to two lands": any lands, an opponent's
/// too.
#[test]
fn pore_over_the_pages_may_untap_an_opponents_land() {
    let s = Scenario::new()
        .hand(P0, &[PORE_OVER_THE_PAGES])
        .battlefield_tapped(P1, &[FOREST])
        .library(P0, &[FOREST, SHOCK, MURDER, PLAINS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PORE_OVER_THE_PAGES,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![forest]);
    assert!(
        !s.object(forest).unwrap().tapped,
        "the opponent's land untaps"
    );
}

/// Press for Answers: taps the creature, it stays tapped through its
/// controller's untap step, and you investigate.
#[test]
fn press_for_answers_taps_and_stuns() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PRESS_FOR_ANSWERS])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &PRESS_FOR_ANSWERS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &cards::token_ids::CLUE).is_some());
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
}

/// Rattlechains: your Spirit spells have flash (other spells don't).
#[test]
fn rattlechains_gives_flash_to_spirit_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[RATTLECHAINS, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, NIBLIS_OF_DUSK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "a non-Spirit creature spell has no flash"
    );
    let s = cast(&s, P0, &NIBLIS_OF_DUSK, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
}

/// Rattlechains: when it enters, target Spirit gains hexproof.
#[test]
fn rattlechains_enter_trigger_targets_a_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[NIBLIS_OF_DUSK])
        .hand(P0, &[RATTLECHAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let niblis = s.find_on_battlefield(P0, &NIBLIS_OF_DUSK).unwrap();
    let s = resolve_top(&cast(&s, P0, &RATTLECHAINS, vec![], Payment::from_pool()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(niblis)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.has_keyword(niblis, Keyword::Hexproof));
}

/// Reckless Scholar: the target player loots.
#[test]
fn reckless_scholar_loots_the_target_player() {
    let s = Scenario::new()
        .battlefield(P0, &[RECKLESS_SCHOLAR])
        .library(P1, &[FOREST, ISLAND])
        .build();
    let scholar = s.find_on_battlefield(P0, &RECKLESS_SCHOLAR).unwrap();
    let i = ability_index(&s, scholar, "Target player draws");
    let s = settle(
        &activate(
            &s,
            P0,
            scholar,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    // The opponent drew their only card and had to discard it.
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(s.player(P1).hand.len(), 0);
}

/// Rise from the Tides: a tapped Zombie for each instant and sorcery card
/// in your graveyard.
#[test]
fn rise_from_the_tides_counts_spells_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[RISE_FROM_THE_TIDES])
        .graveyard(P0, &[SHOCK, GIANT_GROWTH, BEAR_CUB])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &RISE_FROM_THE_TIDES,
        vec![],
        Payment::from_pool(),
    ));
    let zombies: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Zombie Token")
        .collect();
    assert_eq!(zombies.len(), 2);
    assert!(zombies.iter().all(|z| z.tapped));
}

/// Silburlind Snapper: can't attack unless you've cast a noncreature spell
/// this turn.
#[test]
fn silburlind_snapper_needs_a_noncreature_spell_to_attack() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SILBURLIND_SNAPPER])
            .hand(P0, &[SHOCK, GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 2)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let to_attackers = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let s = build();
    let snapper = s.find_on_battlefield(P0, &SILBURLIND_SNAPPER).unwrap();
    let a = to_attackers(&s);
    assert!(try_attack_enlisting(&a, P0, &[snapper], &[], P1).is_err());

    // A creature spell doesn't count.
    let s2 = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let a = to_attackers(&s2);
    assert!(try_attack_enlisting(&a, P0, &[snapper], &[], P1).is_err());

    let s3 = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let a = to_attackers(&s3);
    assert!(try_attack_enlisting(&a, P0, &[snapper], &[], P1).is_ok());
}

/// Stitched Mangler: enters tapped and taps and stuns an opposing creature.
#[test]
fn stitched_mangler_enters_tapped_and_stuns() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[STITCHED_MANGLER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STITCHED_MANGLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = settle(&s);
    let m = s.find_on_battlefield(P0, &STITCHED_MANGLER).unwrap();
    assert!(s.object(m).unwrap().tapped);
    assert!(s.object(bears).unwrap().tapped);
}

/// Stitchwing Skaab: returns tapped from the graveyard for {1}{U} and two
/// discards.
#[test]
fn stitchwing_skaab_recurs() {
    let s = Scenario::new()
        .graveyard(P0, &[STITCHWING_SKAAB])
        .hand(P0, &[SHOCK, MURDER, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let skaab = s.find_in_graveyard(P0, &STITCHWING_SKAAB).unwrap();
    let i = ability_index(&s, skaab, "Return this card");
    let d: Vec<_> = [SHOCK, MURDER]
        .iter()
        .map(|c| s.find_in_hand(P0, c).unwrap())
        .collect();
    let s = settle(
        &activate(
            &s,
            P0,
            skaab,
            i,
            vec![],
            Payment {
                additional: d.iter().map(|c| AdditionalCost::Discard(*c)).collect(),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let skaab = s.find_on_battlefield(P0, &STITCHWING_SKAAB).unwrap();
    assert!(s.object(skaab).unwrap().tapped);
}

/// Startled Awake: mills the opponent thirteen; from the graveyard it
/// returns transformed, as a Persistent Nightmare.
#[test]
fn startled_awake_mills_and_returns_as_a_nightmare() {
    let s = Scenario::new()
        .hand(P0, &[STARTLED_AWAKE_PERSISTENT_NIGHTMARE])
        .unknown_library(P1, 20)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &STARTLED_AWAKE_PERSISTENT_NIGHTMARE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 13);

    let s = Scenario::new()
        .graveyard(P0, &[STARTLED_AWAKE_PERSISTENT_NIGHTMARE])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let card = s
        .find_in_graveyard(P0, &STARTLED_AWAKE_PERSISTENT_NIGHTMARE)
        .unwrap();
    let i = ability_index(&s, card, "onto the battlefield transformed");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let n = s
        .find_on_battlefield(P0, &STARTLED_AWAKE_PERSISTENT_NIGHTMARE)
        .unwrap();
    assert_eq!(face_name(&s, n), "Persistent Nightmare");
}

/// Thing in the Ice: four ice counters; each instant or sorcery you cast
/// removes one; at none it transforms and bounces non-Horrors.
#[test]
fn thing_in_the_ice_transforms_after_four_spells() {
    let s = Scenario::new()
        .hand(P0, &[THING_IN_THE_ICE_AWOKEN_HORROR])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &THING_IN_THE_ICE_AWOKEN_HORROR,
        vec![],
        Payment::from_pool(),
    ));
    let thing = s
        .find_on_battlefield(P0, &THING_IN_THE_ICE_AWOKEN_HORROR)
        .unwrap();
    let ice = CounterKind::Named("ice".to_string());
    assert_eq!(s.object(thing).unwrap().counter(&ice), 4);
    let mut s = s;
    for n in (0..4).rev() {
        s = settle(&cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        if n > 0 {
            assert_eq!(s.object(thing).unwrap().counter(&ice), n);
            assert_eq!(face_name(&s, thing), "Thing in the Ice");
        }
    }
    let thing = s
        .find_on_battlefield(P0, &THING_IN_THE_ICE_AWOKEN_HORROR)
        .unwrap();
    assert_eq!(face_name(&s, thing), "Awoken Horror");
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Trail of Evidence: investigates when you cast an instant or sorcery
/// spell, not a creature spell.
#[test]
fn trail_of_evidence_investigates_on_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAIL_OF_EVIDENCE])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &cards::token_ids::CLUE).is_none());
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &cards::token_ids::CLUE).is_some());
}

/// Uninvited Geist: transforms on combat damage into an unblockable Spirit.
#[test]
fn uninvited_geist_transforms_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[UNINVITED_GEIST_UNIMPEDED_TRESPASSER])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let g = s
        .find_on_battlefield(P0, &UNINVITED_GEIST_UNIMPEDED_TRESPASSER)
        .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[g], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(face_name(&s, g), "Unimpeded Trespasser");
    assert_eq!((s.power(g), s.toughness(g)), (Some(3), Some(3)));
}

/// Vessel of Paramnesia: sacrifice for {U}: target player mills three, you
/// draw.
#[test]
fn vessel_of_paramnesia_mills_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[VESSEL_OF_PARAMNESIA])
        .library(P0, &[FOREST])
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let v = s.find_on_battlefield(P0, &VESSEL_OF_PARAMNESIA).unwrap();
    let i = ability_index(&s, v, "Target player mills");
    let s =
        settle(&activate(&s, P0, v, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &VESSEL_OF_PARAMNESIA).is_none());
}

/// Welcome to the Fold: steals a creature of toughness 2 or less; with
/// madness, up to X.
#[test]
fn welcome_to_the_fold_steals_by_toughness() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[WELCOME_TO_THE_FOLD])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let ok = settle(&cast(
        &s,
        P0,
        &WELCOME_TO_THE_FOLD,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(ok.object(bears).unwrap().controller, P0);
    let no = settle(&cast(
        &s,
        P0,
        &WELCOME_TO_THE_FOLD,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(no.object(angel).unwrap().controller, P1, "toughness 4");

    // Madness with X = 4 takes the Angel.
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WELCOME_TO_THE_FOLD])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = discard_to_madness(&s, &WELCOME_TO_THE_FOLD);
    let card = exiled(&s, &WELCOME_TO_THE_FOLD);
    let s = resolve_top(&s);
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(angel)])
            .x(4)
            .payment(Payment {
                alternative: Some(AlternativeCost::Madness),
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = settle(&s);
    assert_eq!(s.object(angel).unwrap().controller, P0);
}

/// Fevered Visions: each player draws at their own end step; an opponent
/// with four or more cards in hand then takes 2.
#[test]
fn fevered_visions_draws_and_punishes_a_full_hand() {
    let build = |opp_hand: usize| {
        Scenario::new()
            .battlefield(P0, &[FEVERED_VISIONS])
            .library(P0, &[FOREST, FOREST])
            .unknown_library(P1, 20)
            .unknown_hand(P1, opp_hand)
            .build()
    };
    // P0's own end step: P0 draws, takes nothing.
    let s = build(0);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 20);

    // The opponent's end step (after their draw step): two cards in hand
    // become four after the end-step draw, then 2 damage.
    let s = build(2);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::End && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);

    // One card in hand: three after both draws, no damage.
    let s = build(1);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::End && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 20);
}

fn clue_count(s: &GameState, p: PlayerId) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Clue Token")
        .count()
}

/// Erdwal Illuminator: the first investigation each turn makes a second
/// Clue; the second investigation that turn doesn't.
#[test]
fn erdwal_illuminator_investigates_again_the_first_time() {
    let s = Scenario::new()
        .battlefield(P0, &[ERDWAL_ILLUMINATOR])
        .hand(P0, &[CONFIRM_SUSPICIONS, LIGHTNING_BOLT])
        .hand(P1, &[GIANT_GROWTH])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let bolt_spell = s.stack.last().unwrap().source_object();
    let s = cast(
        &s,
        P0,
        &CONFIRM_SUSPICIONS,
        vec![Target::Object(bolt_spell)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(clue_count(&s, P0), 4, "three and one more, once");
    assert_eq!(s.player(P1).life, 20, "the Bolt was countered");
}

/// Confirm Suspicions: counters the spell and investigates three times.
#[test]
fn confirm_suspicions_counters_and_makes_three_clues() {
    let s = Scenario::new()
        .hand(P0, &[CONFIRM_SUSPICIONS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let bolt_spell = s.stack.last().unwrap().source_object();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONFIRM_SUSPICIONS,
        vec![Target::Object(bolt_spell)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(clue_count(&s, P0), 3);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Essence Flux on a merged creature: its cards return apart (731.3c), and
/// each that's a Spirit gets a counter.
#[test]
fn essence_flux_on_a_merged_creature() {
    let (s, pile) = mutate_onto_bear(
        Scenario::new().hand(P0, &[ESSENCE_FLUX]),
        &GEMRAZER,
        &SPECTRAL_SAILOR,
        true,
    );
    let mut s = s;
    while s.pending.is_some() {
        s = choose_targets(&s, P0, vec![]);
    }
    let s = resolve_stack(&s);
    let s = play(&s, P0, &ESSENCE_FLUX, vec![Target::Object(pile)]);
    assert_eq!(pt(&s, bf(&s, P0, &SPECTRAL_SAILOR)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &GEMRAZER)), (4, 4));
}
