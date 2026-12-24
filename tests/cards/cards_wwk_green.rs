//! Behaviour tests for the green Worldwake (WWK) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Omnath, Locus of Mana: "You don't lose unspent green mana as steps and
/// phases end." "Omnath gets +1/+1 for each unspent green mana you have."
/// Two green and one red in the pool: a 3/3; the red empties at the end of
/// the step, the green stays.
#[test]
fn omnath_locus_of_mana_keeps_and_counts_green() {
    let s = Scenario::new()
        .battlefield(P0, &[OMNATH_LOCUS_OF_MANA])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .step(Step::PrecombatMain)
        .build();
    let omnath = s.find_on_battlefield(P0, &OMNATH_LOCUS_OF_MANA).unwrap();
    assert_eq!(s.power(omnath), Some(3));
    assert_eq!(s.toughness(omnath), Some(3));
    let s = advance_until(&s, |s| s.turn.step != Step::PrecombatMain);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 0);
    assert_eq!(s.power(omnath), Some(3));
}

/// Strength of the Tajuru: X = 2, kicked once: two target creatures get
/// two +1/+1 counters each; kicked once, a single target is refused.
#[test]
fn strength_of_the_tajuru_one_more_target_per_kick() {
    let s = Scenario::new()
        .hand(P0, &[STRENGTH_OF_THE_TAJURU])
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let card = s.find_in_hand(P0, &STRENGTH_OF_THE_TAJURU).unwrap();
    let cast = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .x(2)
                .payment(Payment {
                    additional: vec![AdditionalCost::Kicker { times: 1 }],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast(vec![Target::Object(bears)]).is_err());
    let s = resolve_top(&cast(vec![Target::Object(bears), Target::Object(elves)]).unwrap());
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(elves), Some(3));
}

// ----- Avenger of Zendikar to Wolfbriar Elemental -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Avenger of Zendikar: a 0/1 Plant for each land you control; landfall puts a
/// counter (optional) on each Plant.
#[test]
fn avenger_of_zendikar_makes_and_grows_plants() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[AVENGER_OF_ZENDIKAR, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AVENGER_OF_ZENDIKAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let plants = named(&s, P0, "Plant Token");
    assert_eq!(plants.len(), 3);
    assert_eq!(
        (s.power(plants[0]), s.toughness(plants[0])),
        (Some(0), Some(1))
    );
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(
        (s.power(plants[0]), s.toughness(plants[0])),
        (Some(1), Some(2))
    );
}

/// Bestial Menace: a 1/1 Snake, a 2/2 Wolf and a 3/3 Elephant.
#[test]
fn bestial_menace_makes_three_tokens() {
    let s = Scenario::new()
        .hand(P0, &[BESTIAL_MENACE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &BESTIAL_MENACE, vec![], Payment::from_pool()));
    for (name, p) in [("Snake Token", 1), ("Wolf Token", 2), ("Elephant Token", 3)] {
        let id = named(&s, P0, name)[0];
        assert_eq!((s.power(id), s.toughness(id)), (Some(p), Some(p)));
    }
}

/// Canopy Cover: only flying or reach creatures can block the creature, and
/// opponents can't target it.
#[test]
fn canopy_cover_protects_and_evades() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &CANOPY_COVER, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let targeted = {
        let s = act(&s, GameAction::pass(P0));
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
    };
    assert!(targeted.is_err(), "hexproof from opponents");
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: bears,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(giant).is_err());
    assert!(block(angel).is_ok());
}

/// Explore: you may play an additional land this turn; draw a card.
#[test]
fn explore_allows_a_second_land() {
    let s = Scenario::new()
        .hand(P0, &[EXPLORE, FOREST, FOREST, FOREST])
        .library(P0, &[ISLAND; 4])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &EXPLORE, vec![], Payment::from_pool()));
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(named(&s, P0, "Forest").len(), 2);
    let id = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(&s, GameAction::play_land(P0, id).build(), &ApplyFlags::NONE).is_err(),
        "only one additional land"
    );
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew a card");
}

/// Feral Contest: a +1/+1 counter on your creature, and another creature must
/// block it this turn if able.
#[test]
fn feral_contest_forces_a_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, LLANOWAR_ELVES])
        .hand(P0, &[FERAL_CONTEST])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FERAL_CONTEST,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let none = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "the Giant must block");
}

/// Feral Contest, ruling (608.2b): with just the first creature an illegal
/// target, it gets no counter, but the second creature still has to block
/// it.
#[test]
fn feral_contest_still_forces_the_block_when_its_first_target_is_illegal() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, LLANOWAR_ELVES])
        .hand(P0, &[FERAL_CONTEST, GODS_WILLING])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &FERAL_CONTEST,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    );
    // Gods Willing gives the Bears protection from green in response.
    let s = resolve_top(&cast(
        &s,
        P0,
        &GODS_WILLING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let green = Color::ALL.iter().position(|c| *c == Color::Green).unwrap();
    let s = option(&s, P0, green);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    let s = resolve_top(&s);
    assert_eq!(
        s.power(bears),
        Some(2),
        "the illegal target gets no counter"
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let none = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "the Giant must still block the Bears");
}

/// Grappler Spider and Leatherback Baloth: vanilla bodies.
#[test]
fn grappler_spider_and_leatherback_baloth() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAPPLER_SPIDER, LEATHERBACK_BALOTH])
        .build();
    let spider = bf(&s, P0, &GRAPPLER_SPIDER);
    let baloth = bf(&s, P0, &LEATHERBACK_BALOTH);
    assert!(s.has_keyword(spider, Keyword::Reach));
    assert_eq!((s.power(spider), s.toughness(spider)), (Some(2), Some(1)));
    assert_eq!((s.power(baloth), s.toughness(baloth)), (Some(4), Some(5)));
}

/// Graypelt Hunter: trample; a +1/+1 counter (optional) when it or another Ally
/// enters.
#[test]
fn graypelt_hunter_grows_with_allies() {
    let s = Scenario::new()
        .hand(P0, &[GRAYPELT_HUNTER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAYPELT_HUNTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let id = bf(&s, P0, &GRAYPELT_HUNTER);
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
}

/// Groundswell: +2/+2, or +4/+4 if a land entered under your control this turn.
#[test]
fn groundswell_scales_with_landfall() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[GROUNDSWELL, FOREST])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = setup();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let small = resolve_top(&cast(
        &s,
        P0,
        &GROUNDSWELL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(small.power(bears), Some(4));
    let s = play_land(&s, P0, &FOREST);
    let big = resolve_top(&cast(
        &s,
        P0,
        &GROUNDSWELL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((big.power(bears), big.toughness(bears)), (Some(6), Some(6)));
}

/// Harabaz Druid: {T}: X mana of one color, X the number of Allies you control.
#[test]
fn harabaz_druid_makes_mana_for_each_ally() {
    let s = Scenario::new()
        .battlefield(P0, &[HARABAZ_DRUID, STONEWORK_PUMA, GRAYPELT_HUNTER])
        .build();
    let druid = bf(&s, P0, &HARABAZ_DRUID);
    let t = activate_for_mana(&s, P0, druid, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Red), 3);
}

/// Joraga Warcaller: a counter for each kick; other Elves get +1/+1 for each
/// +1/+1 counter on it.
#[test]
fn joraga_warcaller_pumps_other_elves() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .hand(P0, &[JORAGA_WARCALLER])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = resolve_top(&cast(
        &s,
        P0,
        &JORAGA_WARCALLER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 2 }],
            ..Payment::from_pool()
        },
    ));
    let caller = bf(&s, P0, &JORAGA_WARCALLER);
    assert_eq!((s.power(caller), s.toughness(caller)), (Some(3), Some(3)));
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(3), Some(3)));
}

/// Nature's Claim: destroy an artifact or enchantment; its controller gains 4 life.
#[test]
fn natures_claim_gives_the_controller_life() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[NATURES_CLAIM])
        .mana(P0, ManaType::Green, 1)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &NATURES_CLAIM,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURES_CLAIM,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert_eq!(s.player(P1).life, 24);
}

/// Quest for Renewal: a counter (optional) whenever a creature you control
/// becomes tapped; with four, your creatures untap in other players' untap steps.
#[test]
fn quest_for_renewal_untaps_during_other_untap_steps() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_RENEWAL, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let quest = bf(&s, P0, &QUEST_FOR_RENEWAL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(
        s.object(quest)
            .unwrap()
            .counters
            .get(&CounterKind::Named("quest".into()))
            .copied(),
        Some(1)
    );

    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_RENEWAL])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .counters(
            P0,
            &QUEST_FOR_RENEWAL,
            CounterKind::Named("quest".into()),
            4,
        )
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    assert!(
        !s.object(bears).unwrap().tapped,
        "untapped on P1's untap step"
    );
}

/// Slingbow Trap: {G} only while a black flier is attacking; destroys an
/// attacking flier.
#[test]
fn slingbow_trap_needs_a_black_flier() {
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    for (attacker, cheap) in [(VAMPIRE_NIGHTHAWK, true), (SERRA_ANGEL, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[FOREST])
            .battlefield(P1, std::slice::from_ref(&attacker))
            .hand(P0, &[SLINGBOW_TRAP])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build();
        let fly = bf(&s, P1, &attacker);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P1, &[fly], P0);
        let s = act(&s, GameAction::pass(P1));
        let forest = bf(&s, P0, &FOREST);
        let s = activate_for_mana(&s, P0, forest, 0, Payment::default(), ManaType::Green).unwrap();
        let id = s.find_in_hand(P0, &SLINGBOW_TRAP).unwrap();
        let r = cast_from(&s, P0, id, vec![Target::Object(fly)], alt.clone());
        assert_eq!(r.is_ok(), cheap, "{attacker}");
        if let Ok(s) = r {
            assert!(resolve_top(&s).find_in_graveyard(P1, &attacker).is_some());
        }
    }
}

/// Snapping Creeper: landfall, vigilance until end of turn.
#[test]
fn snapping_creeper_gains_vigilance_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[SNAPPING_CREEPER])
        .hand(P0, &[FOREST])
        .build();
    let id = bf(&s, P0, &SNAPPING_CREEPER);
    assert!(!s.has_keyword(id, Keyword::Vigilance));
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    assert!(s.has_keyword(id, Keyword::Vigilance));
}

/// Summit Apes: menace while you control a Mountain.
#[test]
fn summit_apes_have_menace_with_a_mountain() {
    let s = Scenario::new().battlefield(P0, &[SUMMIT_APES]).build();
    assert!(!s.has_keyword(bf(&s, P0, &SUMMIT_APES), Keyword::Menace));
    let s = Scenario::new()
        .battlefield(P0, &[SUMMIT_APES, MOUNTAIN])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &SUMMIT_APES), Keyword::Menace));
}

/// Terastodon: destroy up to three noncreature permanents; each controller gets
/// a 3/3 Elephant for each one destroyed.
#[test]
fn terastodon_trades_permanents_for_elephants() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[SOL_RING, GOLDEN_EGG, GRIZZLY_BEARS])
        .hand(P0, &[TERASTODON])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let mine = bf(&s, P0, &SOL_RING);
    let theirs = bf(&s, P1, &SOL_RING);
    let egg = bf(&s, P1, &GOLDEN_EGG);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &TERASTODON, vec![], Payment::from_pool()));
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bears)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "noncreature only");
    let s = choose_targets(
        &s,
        P0,
        vec![
            Target::Object(mine),
            Target::Object(theirs),
            Target::Object(egg),
        ],
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(named(&s, P0, "Elephant Token").len(), 1);
    assert_eq!(named(&s, P1, "Elephant Token").len(), 2);
}

/// Vastwood Animist: {T}: target land you control becomes an X/X Elemental
/// creature until end of turn, X the number of Allies you control.
#[test]
fn vastwood_animist_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[VASTWOOD_ANIMIST, STONEWORK_PUMA, FOREST])
        .build();
    let animist = bf(&s, P0, &VASTWOOD_ANIMIST);
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, animist, "becomes an X/X");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            animist,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(2), Some(2)));
    let c = s.characteristics(forest).unwrap();
    assert!(c.types.contains(&CardType::Land) && c.types.contains(&CardType::Creature));
}

/// Vastwood Animist: X is read once, as the ability resolves (ruling): an
/// Ally that dies later doesn't shrink the land.
#[test]
fn vastwood_animist_counts_allies_once() {
    let s = Scenario::new()
        .battlefield(P0, &[VASTWOOD_ANIMIST, STONEWORK_PUMA, FOREST])
        .hand(P0, &[TERMINATE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let animist = bf(&s, P0, &VASTWOOD_ANIMIST);
    let puma = bf(&s, P0, &STONEWORK_PUMA);
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, animist, "becomes an X/X");
    let target = vec![Target::Object(forest)];
    let s = resolve_top(&activate(&s, P0, animist, i, target, Payment::default()).unwrap());
    let target = vec![Target::Object(puma)];
    let s = resolve_top(&cast(&s, P0, &TERMINATE, target, Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &STONEWORK_PUMA).is_none());
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(2), Some(2)));
}

/// Vastwood Zendikon: the land is a 6/4 green Elemental; it returns to hand if
/// it dies.
#[test]
fn vastwood_zendikon_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[VASTWOOD_ZENDIKON])
        .hand(P1, &[TERMINATE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VASTWOOD_ZENDIKON,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(6), Some(4)));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &TERMINATE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Wolfbriar Elemental: a 2/2 Wolf for each time it was kicked.
#[test]
fn wolfbriar_elemental_makes_wolves() {
    let s = Scenario::new()
        .hand(P0, &[WOLFBRIAR_ELEMENTAL])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WOLFBRIAR_ELEMENTAL,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 3 }],
            ..Payment::from_pool()
        },
    ));
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Wolf Token").len(), 3);
}

// ----- Rulings -----------------------------------------------------------------

/// Canopy Cover (ruling: not hexproof): "your opponents" are the Aura's
/// controller's. On an opponent's creature, that opponent can't target
/// their own creature, and the Aura's controller still can.
#[test]
fn canopy_cover_on_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &CANOPY_COVER, P1, &HILL_GIANT)
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[GIANT_GROWTH])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_ok(),
        "the Aura's controller can target it"
    );
    let p1 = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &p1,
            P1,
            &GIANT_GROWTH,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "its own controller, the Aura's opponent, can't"
    );
}

/// Canopy Cover: a creature with reach can block the enchanted creature too.
#[test]
fn canopy_cover_lets_reach_creatures_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &CANOPY_COVER, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[GRAPPLER_SPIDER])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let spider = bf(&s, P1, &GRAPPLER_SPIDER);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: spider,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_ok(), "reach can block it");
}

/// Nature's Claim on an enchantment: it's destroyed and its controller gains 4.
#[test]
fn natures_claim_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PACIFISM, P1, &GRIZZLY_BEARS)
        .hand(P0, &[NATURES_CLAIM])
        .mana(P0, ManaType::Green, 1)
        .build();
    let pacifism = bf(&s, P0, &PACIFISM);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURES_CLAIM,
        vec![Target::Object(pacifism)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &PACIFISM).is_some());
    assert_eq!(s.player(P0).life, 24, "its controller gains 4");
    assert_eq!(s.player(P1).life, 20);
}

/// Terastodon with fewer than three targets (or none): only those are destroyed.
#[test]
fn terastodon_with_fewer_targets() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[TERASTODON])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let s = resolve_top(&cast(&s, P0, &TERASTODON, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(named(&s, P1, "Elephant Token").len(), 1);
    assert_eq!(named(&s, P0, "Elephant Token").len(), 0);

    // No targets at all, or declined: no Elephants.
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[TERASTODON])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let s = resolve_top(&cast(&s, P0, &TERASTODON, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    assert!(named(&s, P1, "Elephant Token").is_empty());
}
