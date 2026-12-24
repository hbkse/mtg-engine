//! Behaviour tests for the red Lorwyn (LRW) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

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

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Passes priority until a decision is pending or the stack is empty.
fn pass_until_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

/// Ashling the Pilgrim: {1}{R}: a +1/+1 counter; the third time it resolves
/// in a turn, remove all counters and deal that much damage to each creature
/// and each player.
#[test]
fn ashling_the_pilgrim_explodes_on_the_third_resolution() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHLING_THE_PILGRIM])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let a = bf(&s, P0, &ASHLING_THE_PILGRIM);
    let i = ability_index(&s, a, "Put a +1/+1 counter");
    let s = settle(&activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(a), Some(3), "two counters, no damage yet");
    assert_eq!(s.player(P1).life, 20);
    let s = settle(&activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_graveyard(P0, &ASHLING_THE_PILGRIM).is_some(),
        "3 damage kills it"
    );
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "3 damage kills a 3/3"
    );
}

/// Ashling the Pilgrim, ruling: it counts resolutions, not activations.
#[test]
fn ashling_the_pilgrim_counts_resolutions() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHLING_THE_PILGRIM])
        .mana(P0, ManaType::Red, 6)
        .build();
    let a = bf(&s, P0, &ASHLING_THE_PILGRIM);
    let i = ability_index(&s, a, "Put a +1/+1 counter");
    // Three activations on the stack at once: they resolve one at a time.
    let s = activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap();
    let s = activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap();
    let s = activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 3);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17, "the third resolution");
}

/// Ashling's Prerogative: each creature with mana value of the chosen
/// quality has haste; the others enter tapped.
#[test]
fn ashlings_prerogative_gives_haste_and_taps_the_rest() {
    // 0 = even, 1 = odd.
    for (choice, giant_haste) in [(0usize, true), (1, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[HILL_GIANT, CURSECATCHER])
            .hand(P0, &[ASHLINGS_PREROGATIVE, HILL_GIANT])
            .mana(P0, ManaType::Red, 2)
            .build();
        let giant = bf(&s, P0, &HILL_GIANT);
        let catcher = bf(&s, P0, &CURSECATCHER);
        let s = resolve_top(&cast(
            &s,
            P0,
            &ASHLINGS_PREROGATIVE,
            vec![],
            Payment::from_pool(),
        ));
        let s = option(&s, P0, choice);
        // Hill Giant has mana value 4 (even), Cursecatcher 1 (odd).
        assert_eq!(s.has_keyword(giant, Keyword::Haste), giant_haste);
        assert_eq!(s.has_keyword(catcher, Keyword::Haste), !giant_haste);
    }
}

/// Ashling's Prerogative: creatures without the chosen quality enter tapped.
#[test]
fn ashlings_prerogative_taps_creatures_entering_without_the_quality() {
    let s = Scenario::new()
        .hand(P0, &[ASHLINGS_PREROGATIVE, HILL_GIANT, CURSECATCHER])
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASHLINGS_PREROGATIVE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = settle(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    let s = settle(&cast(&s, P0, &CURSECATCHER, vec![], Payment::from_pool()));
    assert!(
        !s.object(bf(&s, P0, &HILL_GIANT)).unwrap().tapped,
        "even: untapped"
    );
    assert!(
        s.object(bf(&s, P0, &CURSECATCHER)).unwrap().tapped,
        "odd: enters tapped"
    );
}

/// Axegrinder Giant: a vanilla 6/4.
#[test]
fn axegrinder_giant_is_a_six_four() {
    let s = Scenario::new().battlefield(P0, &[AXEGRINDER_GIANT]).build();
    let g = bf(&s, P0, &AXEGRINDER_GIANT);
    assert_eq!((s.power(g), s.toughness(g)), (Some(6), Some(4)));
}

/// Blades of Velis Vel: up to two target creatures each get +2/+0 and gain
/// all creature types until end of turn.
#[test]
fn blades_of_velis_vel_pumps_up_to_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB])
        .hand(P0, &[BLADES_OF_VELIS_VEL, BLADES_OF_VELIS_VEL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast(
        &s,
        P0,
        &BLADES_OF_VELIS_VEL,
        vec![Target::Object(bear), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.power(giant), Some(5));
    assert!(s.characteristics(bear).unwrap().has_subtype("Goblin"));
    assert_eq!(s.power(cub), Some(2));
    // One target is fine too.
    let s = settle(&cast(
        &s,
        P0,
        &BLADES_OF_VELIS_VEL,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(4));
}

/// Blind-Spot Giant: can't attack or block unless you control another Giant.
#[test]
fn blind_spot_giant_needs_another_giant() {
    let attack_ok = |extra: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BLIND_SPOT_GIANT])
            .battlefield(P0, extra)
            .build();
        let g = bf(&s, P0, &BLIND_SPOT_GIANT);
        try_declare_attack(&s, P0, &[g], P1).is_ok()
    };
    assert!(!attack_ok(&[]));
    assert!(!attack_ok(&[GRIZZLY_BEARS]));
    assert!(attack_ok(&[HILL_GIANT]));
    assert!(
        attack_ok(&[BLIND_SPOT_GIANT]),
        "a second Blind-Spot Giant is another Giant"
    );
}

/// Blind-Spot Giant: the same for blocking.
#[test]
fn blind_spot_giant_cant_block_alone() {
    for (extra, ok) in [(&[][..], false), (&[HILL_GIANT][..], true)] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BLIND_SPOT_GIANT])
            .battlefield(P0, extra)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let g = bf(&s, P0, &BLIND_SPOT_GIANT);
        let bear = bf(&s, P1, &GRIZZLY_BEARS);
        let s = attack(&s, P1, &[bear], P0);
        let s = to_declare_blockers(&s);
        assert_eq!(try_declare_blocks(&s, P0, &[(g, bear)]).is_ok(), ok);
    }
}

/// Boggart Forager: {R}, sacrifice it: target player shuffles their library.
#[test]
fn boggart_forager_sacrifices_to_shuffle() {
    let s = Scenario::new()
        .battlefield(P0, &[BOGGART_FORAGER])
        .library(
            P1,
            &[
                FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS, FOREST, ISLAND, SWAMP,
            ],
        )
        .mana(P0, ManaType::Red, 1)
        .build();
    let f = bf(&s, P0, &BOGGART_FORAGER);
    let before = s.player(P1).library.clone();
    let i = ability_index(&s, f, "shuffles their library");
    let s =
        settle(&activate(&s, P0, f, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &BOGGART_FORAGER).is_some());
    let mut a = before.clone();
    let mut b = s.player(P1).library.clone();
    a.sort();
    b.sort();
    assert_eq!(a, b, "same cards");
}

/// Boggart Shenanigans: whenever another Goblin you control is put into a
/// graveyard from the battlefield, you may deal 1 damage to target player or
/// planeswalker.
#[test]
fn boggart_shenanigans_pings_when_a_goblin_dies() {
    for ping in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[BOGGART_SHENANIGANS, BOGGART_FORAGER])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .build();
        let g = bf(&s, P0, &BOGGART_FORAGER);
        assert!(
            s.characteristics(bf(&s, P0, &BOGGART_SHENANIGANS))
                .unwrap()
                .has_subtype("Goblin")
        );
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(g)],
            Payment::from_pool(),
        );
        let s = pass_until_decision(&act(&s, GameAction::pass(P1)));
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        let s = pass_until_decision(&s);
        let s = option(&s, P0, usize::from(ping));
        assert_eq!(s.player(P1).life, if ping { 19 } else { 20 });
    }
}

/// Boggart Sprite-Chaser: as long as you control a Faerie, +1/+1 and flying.
#[test]
fn boggart_sprite_chaser_needs_a_faerie() {
    let stats = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[BOGGART_SPRITE_CHASER])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .build();
        let c = bf(&s, P0, &BOGGART_SPRITE_CHASER);
        (
            s.power(c),
            s.toughness(c),
            s.has_keyword(c, Keyword::Flying),
        )
    };
    assert_eq!(stats(&[], &[]), (Some(1), Some(2), false));
    assert_eq!(stats(&[NIGHTSHADE_STINGER], &[]), (Some(2), Some(3), true));
    assert_eq!(stats(&[], &[NIGHTSHADE_STINGER]), (Some(1), Some(2), false));
}

/// Caterwauling Boggart: Goblins and Elementals you control have menace.
#[test]
fn caterwauling_boggart_gives_menace_to_goblins_and_elementals() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CATERWAULING_BOGGART,
                BOGGART_RAM_GANG,
                ASHLING_THE_PILGRIM,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[SCUZZBACK_SCRAPPER])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &CATERWAULING_BOGGART), Keyword::Menace));
    assert!(s.has_keyword(bf(&s, P0, &BOGGART_RAM_GANG), Keyword::Menace));
    assert!(s.has_keyword(bf(&s, P0, &ASHLING_THE_PILGRIM), Keyword::Menace));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Menace));
    assert!(
        !s.has_keyword(bf(&s, P1, &SCUZZBACK_SCRAPPER), Keyword::Menace),
        "not yours"
    );
}

/// Ceaseless Searblades: whenever you activate an ability of an Elemental,
/// +1/+0 until end of turn.
#[test]
fn ceaseless_searblades_grows_when_an_elemental_activates() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CEASELESS_SEARBLADES,
                ASHLING_THE_PILGRIM,
                GOLDMEADOW_HARRIER,
            ],
        )
        .battlefield(P1, &[ASHLING_THE_PILGRIM])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Red, 2)
        .build();
    let blades = bf(&s, P0, &CEASELESS_SEARBLADES);
    let ashling = bf(&s, P0, &ASHLING_THE_PILGRIM);
    let harrier = bf(&s, P0, &GOLDMEADOW_HARRIER);
    let theirs = bf(&s, P1, &ASHLING_THE_PILGRIM);
    let i = ability_index(&s, ashling, "Put a +1/+1 counter");
    let s = settle(&activate(&s, P0, ashling, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(blades), Some(3));
    // A non-Elemental's ability doesn't count.
    let j = ability_index(&s, harrier, "Tap target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            harrier,
            j,
            vec![Target::Object(theirs)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(blades), Some(3));
}

/// Ceaseless Searblades: mana abilities of Elementals count too.
#[test]
fn ceaseless_searblades_counts_elemental_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[CEASELESS_SEARBLADES, MORSELHOARDER])
        .counters(P0, &MORSELHOARDER, CounterKind::MinusOneMinusOne, 2)
        .build();
    let blades = bf(&s, P0, &CEASELESS_SEARBLADES);
    let m = bf(&s, P0, &MORSELHOARDER);
    let s = activate_for_mana(&s, P0, m, 1, Payment::default(), ManaType::Red).unwrap();
    let s = settle(&s);
    assert_eq!(s.power(blades), Some(3));
}

fn elementals(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == "Elemental Shaman Token")
        .map(|o| o.id)
        .collect()
}

fn evoked() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::from_pool()
    }
}

/// Consuming Bonfire: 4 damage to a non-Elemental creature, or 7 damage to a
/// Treefolk creature.
#[test]
fn consuming_bonfire_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[CONSUMING_BONFIRE])
            .battlefield(P1, &[GRIZZLY_BEARS, OLD_GHASTBARK, SMOKEBRAIDER])
            .mana(P0, ManaType::Red, 5)
            .build()
    };
    let s = build();
    let card = s.find_in_hand(P0, &CONSUMING_BONFIRE).unwrap();
    assert!(
        s.characteristics(card)
            .unwrap()
            .types
            .contains(&CardType::Kindred)
    );
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let tree = s.find_on_battlefield(P1, &OLD_GHASTBARK).unwrap();
    let elemental = s.find_on_battlefield(P1, &SMOKEBRAIDER).unwrap();
    assert!(mode_refused(&s, elemental, 0), "an Elemental");
    let s1 = resolve_top(&cast_mode(
        &s,
        P0,
        &CONSUMING_BONFIRE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s1.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s2 = resolve_top(&cast_mode(
        &s,
        P0,
        &CONSUMING_BONFIRE,
        vec![Target::Object(tree)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(
        s2.find_in_graveyard(P1, &OLD_GHASTBARK).is_some(),
        "7 damage to a 3/6"
    );
    assert!(mode_refused(&s, bears, 1), "a Bear isn't a Treefolk");
}

fn mode_refused(s: &GameState, target: ObjectId, mode: usize) -> bool {
    let card = s.find_in_hand(P0, &CONSUMING_BONFIRE).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(target)])
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Crush Underfoot: "Choose a Giant creature you control. It deals damage equal
/// to its power to target creature." The Giant is chosen on resolution.
#[test]
fn crush_underfoot_has_a_giant_deal_damage() {
    let s = Scenario::new()
        .hand(P0, &[CRUSH_UNDERFOOT])
        .battlefield(P0, &[GIANT_HARBINGER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CRUSH_UNDERFOOT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn crush_underfoot_with_two_giants_asks_which() {
    let s = Scenario::new()
        .hand(P0, &[CRUSH_UNDERFOOT])
        .battlefield(P0, &[GIANT_HARBINGER, HEARTHCAGE_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let big = s.find_on_battlefield(P0, &HEARTHCAGE_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRUSH_UNDERFOOT,
        vec![Target::Object(air)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![big]);
    assert!(
        s.find_in_graveyard(P1, &AIR_ELEMENTAL).is_some(),
        "5 damage"
    );
}

#[test]
fn crush_underfoot_without_a_giant_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[CRUSH_UNDERFOOT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CRUSH_UNDERFOOT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Faultgrinder: "Trample. When this creature enters, destroy target land.
/// Evoke {4}{R}"
#[test]
fn faultgrinder_destroys_a_land() {
    let s = Scenario::new()
        .hand(P0, &[FAULTGRINDER])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Red, 7)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &FAULTGRINDER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    let f = s.find_on_battlefield(P0, &FAULTGRINDER).unwrap();
    assert!(s.has_keyword(f, Keyword::Trample));
}

#[test]
fn faultgrinder_evoked_destroys_and_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[FAULTGRINDER])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &FAULTGRINDER, vec![], evoked()));
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &FAULTGRINDER).is_some());
}

/// Fire-Belly Changeling: changeling; "{R}: +1/+0 until end of turn. Activate
/// no more than twice each turn."
#[test]
fn fire_belly_changeling_pumps_twice_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_BELLY_CHANGELING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let c = s.find_on_battlefield(P0, &FIRE_BELLY_CHANGELING).unwrap();
    assert!(s.characteristics(c).unwrap().has_subtype("Goat"));
    let i = ability_index(&s, c, "+1/+0");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(c), Some(3));
    assert!(activate(&s, P0, c, i, vec![], Payment::from_pool()).is_err());
}

/// Flamekin Bladewhirl: "As an additional cost to cast this spell, reveal an
/// Elemental card from your hand or pay {3}."
#[test]
fn flamekin_bladewhirl_reveals_an_elemental_or_pays_three() {
    let s = Scenario::new()
        .hand(P0, &[FLAMEKIN_BLADEWHIRL, FLAMEKIN_BRAWLER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let brawler = s.find_in_hand(P0, &FLAMEKIN_BRAWLER).unwrap();
    assert!(
        try_cast(&s, P0, &FLAMEKIN_BLADEWHIRL, vec![], Payment::from_pool()).is_err(),
        "neither revealed nor paid"
    );
    let revealed = cast(
        &s,
        P0,
        &FLAMEKIN_BLADEWHIRL,
        vec![],
        Payment {
            additional: vec![AdditionalCost::OneOf(0), AdditionalCost::Reveal(brawler)],
            ..Payment::from_pool()
        },
    );
    assert_eq!(revealed.stack.len(), 1);
    let s = Scenario::new()
        .hand(P0, &[FLAMEKIN_BLADEWHIRL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let paid = resolve_top(&cast(
        &s,
        P0,
        &FLAMEKIN_BLADEWHIRL,
        vec![],
        Payment {
            additional: vec![AdditionalCost::OneOf(1)],
            ..Payment::from_pool()
        },
    ));
    assert!(paid.find_on_battlefield(P0, &FLAMEKIN_BLADEWHIRL).is_some());
}

/// Flamekin Brawler: "{R}: +1/+0 until end of turn."
#[test]
fn flamekin_brawler_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMEKIN_BRAWLER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let b = s.find_on_battlefield(P0, &FLAMEKIN_BRAWLER).unwrap();
    let i = ability_index(&s, b, "+1/+0");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(b), Some(2));
}

/// The Harbingers: search for a creature type card and put it on top.
#[test]
fn flamekin_and_giant_harbingers_tutor_to_the_top() {
    for (harbinger, found, cost, mana) in [
        (FLAMEKIN_HARBINGER, SMOKEBRAIDER, 1, ManaType::Red),
        (GIANT_HARBINGER, HILL_GIANT, 5, ManaType::Red),
    ] {
        for search in [true, false] {
            let s = Scenario::new()
                .hand(P0, std::slice::from_ref(&harbinger))
                .library(P0, &[FOREST, found.clone(), ISLAND, SWAMP])
                .mana(P0, mana, cost)
                .build();
            let _ = HILL_GIANT;
            let target = find_in_library(&s, P0, &found);
            let s = resolve_top(&cast(&s, P0, &harbinger, vec![], Payment::from_pool()));
            let s = resolve_top(&s);
            let s = option(&s, P0, usize::from(search));
            if search {
                let t = target.unwrap();
                let s = choose(&s, P0, vec![t]);
                let top = *s.player(P0).library.first().unwrap();
                assert_eq!(s.object(top).unwrap().card.oracle_id, Some(found.clone()));
            }
        }
    }
}

/// Flamekin Spitfire: "{3}{R}: This creature deals 1 damage to any target."
#[test]
fn flamekin_spitfire_pings() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMEKIN_SPITFIRE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let sp = s.find_on_battlefield(P0, &FLAMEKIN_SPITFIRE).unwrap();
    let i = ability_index(&s, sp, "1 damage to any target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sp,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

/// Giant's Ire: "4 damage to target player or planeswalker. If you control a
/// Giant, draw a card."
#[test]
fn giants_ire_burns_and_draws_with_a_giant() {
    for (battlefield, draws) in [(vec![HILL_GIANT], true), (vec![GRIZZLY_BEARS], false)] {
        let s = Scenario::new()
            .hand(P0, &[GIANTS_IRE])
            .battlefield(P0, &battlefield)
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Red, 4)
            .build();
        let hand_before = s.player(P0).hand.len();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GIANTS_IRE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P1).life, 16);
        assert_eq!(
            s.player(P0).hand.len(),
            hand_before - 1 + usize::from(draws)
        );
    }
}

/// Glarewielder: "Haste. When this creature enters, up to two target creatures
/// can't block this turn. Evoke {1}{R}"
#[test]
fn glarewielder_stops_two_creatures_from_blocking() {
    let s = Scenario::new()
        .hand(P0, &[GLAREWIELDER])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, AIR_ELEMENTAL, WASP_LANCER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let lancer = s.find_on_battlefield(P1, &WASP_LANCER).unwrap();
    let s = resolve_top(&cast(&s, P0, &GLAREWIELDER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(air)]);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(air, giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(lancer, giant)]).is_ok());
}

#[test]
fn glarewielder_can_be_evoked_with_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[GLAREWIELDER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GLAREWIELDER, vec![], evoked()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &GLAREWIELDER).is_some());
}

/// Goatnapper: "When this creature enters, untap target Goat and gain control
/// of it until end of turn. It gains haste until end of turn."
#[test]
fn goatnapper_borrows_a_goat() {
    let s = Scenario::new()
        .hand(P0, &[GOATNAPPER])
        .battlefield_tapped(P1, &[FIRE_BELLY_CHANGELING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 3)
        .build();
    let goat = s.find_on_battlefield(P1, &FIRE_BELLY_CHANGELING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &GOATNAPPER, vec![], Payment::from_pool()));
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
        "not a Goat"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(goat)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(goat).unwrap().controller, P0);
    assert!(!s.object(goat).unwrap().tapped);
    assert!(s.has_keyword(goat, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(
        s.object(goat).unwrap().controller,
        P1,
        "control ends at end of turn"
    );
}

/// Hearthcage Giant: two 3/1 Elemental Shaman tokens, and "Sacrifice an
/// Elemental: Target Giant creature gets +3/+1 until end of turn."
#[test]
fn hearthcage_giant_makes_elementals_and_sacrifices_them_for_power() {
    let s = Scenario::new()
        .hand(P0, &[HEARTHCAGE_GIANT])
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEARTHCAGE_GIANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let tokens = elementals(&s, P0);
    assert_eq!(tokens.len(), 2);
    let g = s.find_on_battlefield(P0, &HEARTHCAGE_GIANT).unwrap();
    let i = ability_index(&s, g, "Sacrifice an Elemental");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![Target::Object(g)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(tokens[0])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(g), s.toughness(g)), (Some(8), Some(6)));
    assert_eq!(elementals(&s, P0).len(), 1);
}

/// Heat Shimmer: "Create a token that's a copy of target creature, except it
/// has haste and 'At the beginning of the end step, exile this token.'"
#[test]
fn heat_shimmer_copies_a_creature_until_end_step() {
    let s = Scenario::new()
        .hand(P0, &[HEAT_SHIMMER])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEAT_SHIMMER,
        vec![Target::Object(air)],
        Payment::from_pool(),
    ));
    let token = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token)
        .unwrap()
        .id;
    assert_eq!(s.characteristics(token).unwrap().name, "Air Elemental");
    assert!(s.has_keyword(token, Keyword::Haste) && s.has_keyword(token, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(
        !s.permanents()
            .any(|o| o.controller == P0 && o.card.is_token),
        "exiled at the beginning of the end step"
    );
    assert!(
        s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some(),
        "the original stays"
    );
}

/// Hostility: "Haste. If a spell you control would deal damage to an opponent,
/// prevent that damage. Create a 3/1 red Elemental Shaman creature token with
/// haste for each 1 damage prevented this way."
#[test]
fn hostility_turns_spell_damage_to_an_opponent_into_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[HOSTILITY, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let h = s.find_on_battlefield(P0, &HOSTILITY).unwrap();
    assert!(s.has_keyword(h, Keyword::Haste));
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P1).life, 20, "prevented");
    let tokens = elementals(&s, P0);
    assert_eq!(tokens.len(), 2);
    assert!(tokens.iter().all(|t| s.has_keyword(*t, Keyword::Haste)));
}

#[test]
fn hostility_ignores_damage_to_creatures_and_opposing_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HOSTILITY, GRIZZLY_BEARS, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(
        s.player(P0).life,
        18,
        "not a spell Hostility's controller controls"
    );
    assert!(elementals(&s, P0).is_empty());
}

#[test]
fn hostility_shuffles_itself_into_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[HOSTILITY])
        .hand(P1, &[HEROS_DOWNFALL])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .library(P0, &[FOREST, ISLAND])
        .active_player(P1)
        .build();
    let h = s.find_on_battlefield(P0, &HOSTILITY).unwrap();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let s = settle(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(h)],
        Payment::tap(&swamps),
    ));
    assert!(find_in_library(&s, P0, &HOSTILITY).is_some());
}

/// Hurly-Burly: 1 damage to each creature without flying, or with flying.
#[test]
fn hurly_burly_hits_fliers_or_non_fliers() {
    for (mode, dies, survives) in [
        (0, ELITE_VANGUARD, NECTAR_FAERIE),
        (1, NECTAR_FAERIE, ELITE_VANGUARD),
    ] {
        let s = Scenario::new()
            .hand(P0, &[HURLY_BURLY])
            .battlefield(P0, &[ELITE_VANGUARD])
            .battlefield(P1, &[NECTAR_FAERIE])
            .mana(P0, ManaType::Red, 2)
            .build();
        let s = resolve_top(&cast_mode(
            &s,
            P0,
            &HURLY_BURLY,
            vec![],
            Payment::from_pool(),
            Some(mode),
        ));
        let in_gy = |c: &OracleId| {
            s.find_in_graveyard(P0, c).is_some() || s.find_in_graveyard(P1, c).is_some()
        };
        assert!(in_gy(&dies), "mode {mode}");
        assert!(!in_gy(&survives), "mode {mode}");
    }
}

/// Incandescent Soulstoke: "Other Elemental creatures you control get +1/+1.
/// {1}{R}, {T}: You may put an Elemental creature card from your hand onto the
/// battlefield. That creature gains haste until end of turn. Sacrifice it at
/// the beginning of the next end step."
#[test]
fn incandescent_soulstoke_pumps_other_elementals() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[INCANDESCENT_SOULSTOKE, FLAMEKIN_BRAWLER, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[FLAMEKIN_BRAWLER])
        .build();
    let soul = s.find_on_battlefield(P0, &INCANDESCENT_SOULSTOKE).unwrap();
    let brawler = s.find_on_battlefield(P0, &FLAMEKIN_BRAWLER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &FLAMEKIN_BRAWLER).unwrap();
    assert_eq!(s.power(soul), Some(2), "not itself");
    assert_eq!(s.power(brawler), Some(1));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(theirs), Some(0));
}

#[test]
fn incandescent_soulstoke_cheats_an_elemental_in_until_end_step() {
    for put in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[INCANDESCENT_SOULSTOKE])
            .hand(P0, &[FLAMEKIN_BRAWLER, GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 2)
            .build();
        let soul = s.find_on_battlefield(P0, &INCANDESCENT_SOULSTOKE).unwrap();
        let brawler = s.find_in_hand(P0, &FLAMEKIN_BRAWLER).unwrap();
        let i = ability_index(&s, soul, "put an Elemental creature card");
        let s = resolve_top(&activate(&s, P0, soul, i, vec![], Payment::from_pool()).unwrap());
        let s = choose(&s, P0, if put { vec![brawler] } else { vec![] });
        if put {
            let b = s.find_on_battlefield(P0, &FLAMEKIN_BRAWLER).unwrap();
            assert!(s.has_keyword(b, Keyword::Haste));
            let s = advance_until(&s, |s| s.turn.step == Step::End);
            let s = settle(&s);
            assert!(
                s.find_in_graveyard(P0, &FLAMEKIN_BRAWLER).is_some(),
                "sacrificed"
            );
        } else {
            assert!(s.find_on_battlefield(P0, &FLAMEKIN_BRAWLER).is_none());
        }
    }
}

/// Incendiary Command: choose two.
fn cast_command(s: &GameState, targets: Vec<Target>, modes: Vec<usize>) -> GameState {
    let card = s.find_in_hand(P0, &INCENDIARY_COMMAND).unwrap();
    settle(&act(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
    ))
}

#[test]
fn incendiary_command_burns_a_player_and_sweeps_creatures() {
    let s = Scenario::new()
        .hand(P0, &[INCENDIARY_COMMAND])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast_command(&s, vec![Target::Player(P1)], vec![0, 1]);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some(),
        "4/4 survives 2"
    );
}

#[test]
fn incendiary_command_destroys_a_nonbasic_land_and_wheels_hands() {
    let land = CardDefinition::land(OracleId::new("test-nonbasic"), "Test Nonbasic");
    let s = Scenario::new()
        .hand(P0, &[INCENDIARY_COMMAND, SHOCK, FOREST])
        .hand(P1, &[ISLAND, SWAMP, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .permanent(P1, land)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 5)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let nonbasic = s.find_on_battlefield_named(P1, "Test Nonbasic").unwrap();
    let card = s.find_in_hand(P0, &INCENDIARY_COMMAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(forest)])
                .payment(Payment::from_pool())
                .modes(vec![2, 3])
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "a basic land"
    );
    let s = cast_command(&s, vec![Target::Object(nonbasic)], vec![2, 3]);
    assert!(s.find_on_battlefield_named(P1, "Test Nonbasic").is_none());
    assert_eq!(s.player(P0).hand.len(), 2, "discarded two, drew two");
    assert_eq!(s.player(P1).hand.len(), 3, "discarded three, drew three");
    assert!(s.find_in_hand(P1, &ISLAND).is_none() || s.find_in_graveyard(P1, &ISLAND).is_some());
}

/// Ingot Chewer: destroy target artifact; evoke {R}.
#[test]
fn ingot_chewer_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[INGOT_CHEWER])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Red, 5)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(&s, P0, &INGOT_CHEWER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &INGOT_CHEWER).is_some());
}

#[test]
fn ingot_chewer_evoked_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[INGOT_CHEWER])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(&s, P0, &INGOT_CHEWER, vec![], evoked()));
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &INGOT_CHEWER).is_some());
}

/// Inner-Flame Acolyte: "When this creature enters, target creature gets +2/+0
/// and gains haste until end of turn. Evoke {R}"
#[test]
fn inner_flame_acolyte_pumps_and_hastes_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[INNER_FLAME_ACOLYTE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &INNER_FLAME_ACOLYTE, vec![], evoked()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Haste));
    let s = settle(&s);
    assert!(
        s.find_in_graveyard(P0, &INNER_FLAME_ACOLYTE).is_some(),
        "evoked, sacrificed"
    );
}

/// Inner-Flame Igniter: "+1/+0 to your creatures; the third time this ability
/// has resolved this turn, first strike too."
#[test]
fn inner_flame_igniter_gives_first_strike_on_the_third_resolution() {
    let s = Scenario::new()
        .battlefield(P0, &[INNER_FLAME_IGNITER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 12)
        .build();
    let ig = s.find_on_battlefield(P0, &INNER_FLAME_IGNITER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, ig, "Creatures you control get +1/+0");
    let mut s = s;
    for n in 1..=4 {
        s = resolve_top(&activate(&s, P0, ig, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.power(bears), Some(2 + n), "resolution {n}");
        assert_eq!(
            s.has_keyword(bears, Keyword::FirstStrike),
            n >= 3 && n == 3 || n == 4,
            "n={n}"
        );
    }
}

/// Lowland Oaf: "{T}: Target Goblin creature you control gets +1/+0 and gains
/// flying until end of turn. Sacrifice that creature at the beginning of the
/// next end step."
#[test]
fn lowland_oaf_flies_a_goblin_and_sacrifices_it() {
    let s = Scenario::new()
        .battlefield(P0, &[LOWLAND_OAF, EXILED_BOGGART, GRIZZLY_BEARS])
        .build();
    let oaf = s.find_on_battlefield(P0, &LOWLAND_OAF).unwrap();
    let boggart = s.find_on_battlefield(P0, &EXILED_BOGGART).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, oaf, "Target Goblin creature");
    assert!(
        activate(
            &s,
            P0,
            oaf,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "not a Goblin"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            oaf,
            i,
            vec![Target::Object(boggart)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(boggart), Some(3));
    assert!(s.has_keyword(boggart, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &EXILED_BOGGART).is_none());
}

/// Mudbutton Torchrunner: "When this creature dies, it deals 3 damage to any
/// target."
#[test]
fn mudbutton_torchrunner_deals_three_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[MUDBUTTON_TORCHRUNNER, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let t = s.find_on_battlefield(P0, &MUDBUTTON_TORCHRUNNER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(t)],
        Payment::tap(&[mountain]),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Needle Drop: "1 damage to any target that was dealt damage this turn. Draw
/// a card."
#[test]
fn needle_drop_needs_a_target_that_was_dealt_damage() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, NEEDLE_DROP])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[AIR_ELEMENTAL, HILL_GIANT])
        .unknown_library(P0, 3)
        .build();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    assert!(
        try_cast(
            &s,
            P0,
            &NEEDLE_DROP,
            vec![Target::Object(air)],
            Payment::tap(&mountains[..1])
        )
        .is_err(),
        "undamaged creature"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &NEEDLE_DROP,
            vec![Target::Player(P1)],
            Payment::tap(&mountains[..1])
        )
        .is_err(),
        "undamaged player"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(air)],
        Payment::tap(&mountains[..1]),
    ));
    let hand_before = s.player(P0).hand.len();
    assert!(
        try_cast(
            &s,
            P0,
            &NEEDLE_DROP,
            vec![Target::Object(giant)],
            Payment::tap(&mountains[1..])
        )
        .is_err(),
        "a different creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEEDLE_DROP,
        vec![Target::Object(air)],
        Payment::tap(&mountains[1..]),
    ));
    assert_eq!(s.player(P0).hand.len(), hand_before, "cast one, drew one");
}

#[test]
fn needle_drop_can_target_a_damaged_player() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, NEEDLE_DROP])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .unknown_library(P0, 3)
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[..1]),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEEDLE_DROP,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[1..]),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Smokebraider: "{T}: Add two mana in any combination of colors. Spend this
/// mana only to cast Elemental spells or activate abilities of Elementals."
#[test]
fn smokebraider_mana_is_for_elementals_only() {
    let s = Scenario::new()
        .battlefield(P0, &[SMOKEBRAIDER])
        .hand(P0, &[GRIZZLY_BEARS, FLAMEKIN_HARBINGER])
        .build();
    let sb = s.find_on_battlefield(P0, &SMOKEBRAIDER).unwrap();
    let s = apply(
        &s,
        GameAction::activate(P0, sb, 0)
            .payment(Payment {
                additional: vec![AdditionalCost::ManaCombination {
                    source: sb,
                    ability: 0,
                    mana: vec![ManaType::Red, ManaType::Green],
                }],
                ..Payment::default()
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "not an Elemental spell"
    );
    let s = cast(&s, P0, &FLAMEKIN_HARBINGER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Soulbright Flamekin: {2}: target creature gains trample; the third time it
/// resolves in a turn, you may add eight red mana.
#[test]
fn soulbright_flamekin_adds_eight_red_on_the_third_resolution() {
    for take in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[SOULBRIGHT_FLAMEKIN, GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 6)
            .build();
        let f = bf(&s, P0, &SOULBRIGHT_FLAMEKIN);
        let bear = bf(&s, P0, &GRIZZLY_BEARS);
        let i = ability_index(&s, f, "gains trample");
        let mut s = s;
        for n in 1..=3 {
            s = settle(
                &activate(
                    &s,
                    P0,
                    f,
                    i,
                    vec![Target::Object(bear)],
                    Payment::from_pool(),
                )
                .unwrap(),
            );
            if n < 3 {
                assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 0);
                assert!(s.pending.is_none());
            }
        }
        assert!(s.has_keyword(bear, Keyword::Trample));
        let s = option(&s, P0, usize::from(take));
        assert_eq!(
            s.player(P0).mana_pool.get(ManaType::Red),
            if take { 8 } else { 0 }
        );
    }
}

/// Stinkdrinker Daredevil: Giant spells you cast cost {2} less.
#[test]
fn stinkdrinker_daredevil_discounts_giant_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[STINKDRINKER_DAREDEVIL])
        .hand(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_ok());
    let s = Scenario::new()
        .battlefield(P0, &[STINKDRINKER_DAREDEVIL])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    // Not for non-Giants.
    let s = Scenario::new()
        .battlefield(P0, &[STINKDRINKER_DAREDEVIL])
        .hand(P0, &[HEARTMENDER])
        .mana(P0, ManaType::Green, 2)
        .build();
    assert!(try_cast(&s, P0, &HEARTMENDER, vec![], Payment::from_pool()).is_err());
}

/// Sunrise Sovereign: other Giant creatures you control get +2/+2 and have
/// trample.
#[test]
fn sunrise_sovereign_pumps_other_giants() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNRISE_SOVEREIGN, HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let sov = bf(&s, P0, &SUNRISE_SOVEREIGN);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(5)));
    assert!(s.has_keyword(giant, Keyword::Trample));
    assert_eq!(
        (s.power(sov), s.toughness(sov)),
        (Some(5), Some(5)),
        "not itself"
    );
    assert!(!s.has_keyword(sov, Keyword::Trample));
    assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(2));
    assert_eq!(s.power(bf(&s, P1, &HILL_GIANT)), Some(3), "not yours");
}

/// Tar Pitcher: {T}, sacrifice a Goblin: 2 damage to any target.
#[test]
fn tar_pitcher_sacrifices_a_goblin_to_deal_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[TAR_PITCHER, BOGGART_FORAGER, GRIZZLY_BEARS])
        .build();
    let t = bf(&s, P0, &TAR_PITCHER);
    let forager = bf(&s, P0, &BOGGART_FORAGER);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, t, "Sacrifice a Goblin");
    let pay = |c| Payment {
        additional: vec![AdditionalCost::Sacrifice(c)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, t, i, vec![Target::Player(P1)], pay(bear)).is_err(),
        "not a Goblin"
    );
    let s = settle(&activate(&s, P0, t, i, vec![Target::Player(P1)], pay(forager)).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &BOGGART_FORAGER).is_some());
}

/// Tar Pitcher: it may sacrifice itself.
#[test]
fn tar_pitcher_can_sacrifice_itself() {
    let s = Scenario::new().battlefield(P0, &[TAR_PITCHER]).build();
    let t = bf(&s, P0, &TAR_PITCHER);
    let i = ability_index(&s, t, "Sacrifice a Goblin");
    let s = settle(
        &activate(
            &s,
            P0,
            t,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(t)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
}

/// Thundercloud Shaman: when it enters, it deals damage equal to the number
/// of Giants you control to each non-Giant creature.
#[test]
fn thundercloud_shaman_damages_non_giants() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[THUNDERCLOUD_SHAMAN])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let theirs = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &THUNDERCLOUD_SHAMAN,
        vec![],
        Payment::from_pool(),
    ));
    // Two Giants (Hill Giant and the Shaman): 2 damage to each non-Giant.
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(s.object(theirs).unwrap().damage, 0, "Giants are safe");
    assert_eq!(s.object(bf(&s, P0, &HILL_GIANT)).unwrap().damage, 0);
}

/// Answers a clash: both players keep their revealed card on top (APNAP).
fn keep_tops(s: &GameState) -> GameState {
    option(&option(s, P0, 0), P1, 0)
}

/// Adder-Staff Boggart: a won clash gives it a +1/+1 counter.
#[test]
fn adder_staff_boggart_grows_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[ADDER_STAFF_BOGGART])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADDER_STAFF_BOGGART,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_tops(&resolve_top(&s));
    assert_eq!(s.power(bf(&s, P0, &ADDER_STAFF_BOGGART)), Some(3));
}

/// Changeling Berserker: with nothing to champion it's sacrificed; with a
/// creature it champions it and has haste.
#[test]
fn changeling_berserker_champions_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[CHANGELING_BERSERKER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANGELING_BERSERKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![bears]);
    let berserker = bf(&s, P0, &CHANGELING_BERSERKER);
    assert!(s.has_keyword(berserker, Keyword::Haste));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // Alone, it's sacrificed.
    let s = Scenario::new()
        .hand(P0, &[CHANGELING_BERSERKER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &CHANGELING_BERSERKER,
        vec![],
        Payment::from_pool(),
    )));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P0, &CHANGELING_BERSERKER).is_some());
}

/// Lash Out: 3 damage to the creature; a won clash deals 3 more to its
/// controller.
#[test]
fn lash_out_hits_the_controller_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[LASH_OUT])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = keep_tops(&resolve_top(&cast(
        &s,
        P0,
        &LASH_OUT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )));
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert_eq!(s.player(P1).life, 17);
}

/// Nova Chaser: champions an Elemental; a 10/2 trampler.
#[test]
fn nova_chaser_champions_an_elemental() {
    let s = Scenario::new()
        .hand(P0, &[NOVA_CHASER])
        .battlefield(P0, &[FLAMEKIN_BRAWLER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let brawler = bf(&s, P0, &FLAMEKIN_BRAWLER);
    let s = resolve_top(&cast(&s, P0, &NOVA_CHASER, vec![], Payment::from_pool()));
    let s = choose(&resolve_top(&s), P0, vec![brawler]);
    let chaser = bf(&s, P0, &NOVA_CHASER);
    assert!(s.has_keyword(chaser, Keyword::Trample));
    assert!(s.find_on_battlefield(P0, &FLAMEKIN_BRAWLER).is_none());
}

/// Rebellion of the Flamekin: whenever you clash, you may pay {1} for a
/// 3/1 Elemental Shaman, which gains haste if you won.
#[test]
fn rebellion_of_the_flamekin_makes_a_hasty_shaman_on_a_won_clash() {
    let s = Scenario::new()
        .battlefield(P0, &[REBELLION_OF_THE_FLAMEKIN])
        .hand(P0, &[ADDER_STAFF_BOGGART])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADDER_STAFF_BOGGART,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_tops(&resolve_top(&s));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let shaman = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Elemental Shaman Token")
        .map(|o| o.id)
        .expect("a token");
    assert!(s.has_keyword(shaman, Keyword::Haste));
}

/// Incendiary Command: every hand is discarded before anyone draws (rule
/// 608.2e).
#[test]
fn incendiary_command_discards_both_hands_before_the_draws() {
    let s = Scenario::new()
        .hand(P0, &[INCENDIARY_COMMAND, SHOCK])
        .hand(P1, &[ISLAND, SWAMP])
        .graveyard(P0, &[DARKBLAST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast_command(&s, vec![], vec![1, 3]);
    // The first player's draw, which dredge may replace.
    assert!(s.pending.is_some());
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (0, 0));
    let s = option(&s, P0, 0);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (1, 2));
}
