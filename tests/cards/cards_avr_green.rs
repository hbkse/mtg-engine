//! Behaviour tests for the green Avacyn Restored (AVR) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// `card` (a soulbond creature) on P0's battlefield; Grizzly Bears is cast
/// and paired with it (soulbond's second ability, 702.95a). Returns the
/// state, the soulbond creature and the Bears.
fn soulbond_paired_with_bears(card: OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&card))
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "soulbond triggered");
    let s = option(&resolve_top(&s), P0, 1);
    let me = s.find_on_battlefield(P0, &card).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(me).unwrap().paired.map(|p| p.with), Some(bears));
    (s, me, bears)
}

/// Both paired creatures have `keyword`; neither has it unpaired.
fn soulbond_grants(card: OracleId, keyword: Keyword) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&card))
        .build();
    let me = s.find_on_battlefield(P0, &card).unwrap();
    assert!(!s.has_keyword(me, keyword), "unpaired");
    let (s, me, bears) = soulbond_paired_with_bears(card);
    assert!(s.has_keyword(me, keyword));
    assert!(s.has_keyword(bears, keyword));
}

/// Each paired creature gets +`n`/+`n`.
fn soulbond_pumps(card: OracleId, n: i32) {
    let (s, me, bears) = soulbond_paired_with_bears(card);
    let base = s.object(me).unwrap().card.power.unwrap();
    assert_eq!(s.power(me), Some(base + n));
    assert_eq!(s.power(bears), Some(2 + n));
    assert_eq!(s.toughness(bears), Some(2 + n));
}

/// Geist Trappers: paired, both creatures have reach.
#[test]
fn geist_trappers_pair_has_reach() {
    soulbond_grants(GEIST_TRAPPERS, Keyword::Reach);
}

/// Nightshade Peddler: paired, both creatures have deathtouch.
#[test]
fn nightshade_peddler_pair_has_deathtouch() {
    soulbond_grants(NIGHTSHADE_PEDDLER, Keyword::Deathtouch);
}

/// Pathbreaker Wurm: paired, both creatures have trample.
#[test]
fn pathbreaker_wurm_pair_has_trample() {
    soulbond_grants(PATHBREAKER_WURM, Keyword::Trample);
}

/// Druid's Familiar: paired, each creature gets +2/+2.
#[test]
fn druids_familiar_pair_gets_plus_two() {
    soulbond_pumps(DRUIDS_FAMILIAR, 2);
}

/// Trusted Forcemage: paired, each creature gets +1/+1.
#[test]
fn trusted_forcemage_pair_gets_plus_one() {
    soulbond_pumps(TRUSTED_FORCEMAGE, 1);
}

/// Wolfir Silverheart: paired, each creature gets +4/+4.
#[test]
fn wolfir_silverheart_pair_gets_plus_four() {
    soulbond_pumps(WOLFIR_SILVERHEART, 4);
}

/// Diregraf Escort: paired, both creatures have protection from Zombies.
#[test]
fn diregraf_escort_pair_has_protection_from_zombies() {
    let (s, me, bears) = soulbond_paired_with_bears(DIREGRAF_ESCORT);
    for id in [me, bears] {
        assert!(
            s.abilities_of(id)
                .iter()
                .any(|a| matches!(a, Ability::ProtectionFrom(_))),
            "protection from Zombies"
        );
    }
}

/// Flowering Lumberknot: it can't attack unless it's paired with a
/// creature with soulbond; paired with one, it can.
#[test]
fn flowering_lumberknot_attacks_only_paired_with_soulbond() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOWERING_LUMBERKNOT, GRIZZLY_BEARS])
        .build();
    let knot = s.find_on_battlefield(P0, &FLOWERING_LUMBERKNOT).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let refused = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: knot,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "unpaired, it can't attack");

    // Trusted Forcemage (soulbond) enters and pairs with it.
    let s = Scenario::new()
        .battlefield(P0, &[FLOWERING_LUMBERKNOT])
        .hand(P0, &[TRUSTED_FORCEMAGE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let knot = s.find_on_battlefield(P0, &FLOWERING_LUMBERKNOT).unwrap();
    let mage = s.find_in_hand(P0, &TRUSTED_FORCEMAGE).unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, mage, vec![], Payment::from_pool()).unwrap(),
    ));
    let s = choose(&s, P0, vec![knot]);
    assert_eq!(s.power(knot), Some(6), "paired with the Forcemage");
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[knot], P1);
    assert!(s.object(knot).unwrap().is_attacking());
}

/// Flowering Lumberknot: unpaired, it can't block either.
#[test]
fn flowering_lumberknot_cant_block_unpaired() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOWERING_LUMBERKNOT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .build();
    let knot = s.find_on_battlefield(P0, &FLOWERING_LUMBERKNOT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
    let refused = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: knot,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
}

/// Joint Assault: the target gets +2/+2, and so does the creature it's
/// paired with; an unpaired target alone.
#[test]
fn joint_assault_pumps_the_pair() {
    let s = Scenario::new()
        .battlefield(P0, &[TRUSTED_FORCEMAGE])
        .hand(P0, &[GRIZZLY_BEARS, JOINT_ASSAULT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    let s = option(&resolve_top(&s), P0, 1);
    let mage = s.find_on_battlefield(P0, &TRUSTED_FORCEMAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ja = s.find_in_hand(P0, &JOINT_ASSAULT).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            ja,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(5), "2 + 1 (paired) + 2");
    assert_eq!(s.power(mage), Some(5), "its partner too");

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, TRUSTED_FORCEMAGE])
        .hand(P0, &[JOINT_ASSAULT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mage = s.find_on_battlefield(P0, &TRUSTED_FORCEMAGE).unwrap();
    let ja = s.find_in_hand(P0, &JOINT_ASSAULT).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            ja,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(mage), Some(2), "unpaired: alone");
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn miracle_step(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, library)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    advance_until(&s, |s| s.pending.is_some() || s.turn.step == Step::Draw)
}

fn miracle_cast(s: &GameState, card: ObjectId, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::Miracle { .. })),
        "{:?}",
        s.pending
    );
    let s = resolve_top(&option(s, P0, 1));
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    let pay = Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::tap(&lands[..1])
    };
    settle(&cast_from(&s, P0, card, targets, pay).unwrap())
}

/// Abundant Growth: draws a card; the land taps for any color.
#[test]
fn abundant_growth_draws_and_taps_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[ABUNDANT_GROWTH])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 1)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ABUNDANT_GROWTH,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    let s = activate_for_mana(&s, P0, forest, 1, Payment::default(), ManaType::Red).unwrap();
    assert!(s.player(P0).mana_pool.total() >= 1);
}

/// Blessings of Nature: four counters among any number of creatures; miracle.
#[test]
fn blessings_of_nature_distributes_four_counters() {
    let s = Scenario::new()
        .hand(P0, &[BLESSINGS_OF_NATURE])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &BLESSINGS_OF_NATURE,
        vec![
            Target::Object(b),
            Target::Object(b),
            Target::Object(b),
            Target::Object(c),
        ],
        Payment::from_pool(),
    ));
    assert_eq!((plus(&s, b), plus(&s, c)), (3, 1));
    let s = miracle_step(&[BLESSINGS_OF_NATURE]);
    let card = s.find_in_hand(P0, &BLESSINGS_OF_NATURE).unwrap();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = miracle_cast(&s, card, vec![Target::Object(b); 4]);
    assert_eq!(plus(&s, b), 4);
}

/// Bower Passage, Champion of Lambholt, Howlgeist and Wandering Wolf:
/// blocking restrictions.
#[test]
fn power_and_flying_blocking_restrictions() {
    // Bower Passage: fliers can't block your creatures.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, BOWER_PASSAGE])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[b], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(angel, b)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(cub, b)]).is_ok());
    // Wandering Wolf (power 2): a 1-power creature can't block it.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WANDERING_WOLF])
        .battlefield(P1, &[DOOMED_TRAVELER, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let w = s.find_on_battlefield(P0, &WANDERING_WOLF).unwrap();
    let t = s.find_on_battlefield(P1, &DOOMED_TRAVELER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[w], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(t, w)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, w)]).is_ok());
    // Howlgeist (power 4) and undying.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HOWLGEIST])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let h = s.find_on_battlefield(P0, &HOWLGEIST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[h], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, h)]).is_err());
    // Champion of Lambholt grows when a creature enters and protects the team.
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[CHAMPION_OF_LAMBHOLT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let c = s.find_on_battlefield(P0, &CHAMPION_OF_LAMBHOLT).unwrap();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(plus(&s, c), 1);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHAMPION_OF_LAMBHOLT, GRIZZLY_BEARS])
        .counters(P0, &CHAMPION_OF_LAMBHOLT, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[DOOMED_TRAVELER, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let g = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = s.find_on_battlefield(P1, &DOOMED_TRAVELER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[g], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        try_declare_blocks(&s, P1, &[(t, g)]).is_err(),
        "power 1 < 3"
    );
    assert!(
        try_declare_blocks(&s, P1, &[(cub, g)]).is_err(),
        "power 2 < 3"
    );
}

#[test]
fn howlgeist_returns_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[HOWLGEIST])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let h = s.find_on_battlefield(P0, &HOWLGEIST).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(h)],
        Payment::from_pool(),
    ));
    let h = s.find_on_battlefield(P0, &HOWLGEIST).unwrap();
    assert_eq!(stats(&s, h), (Some(5), Some(3)));
}

/// Druids' Repository: counters when your creatures attack; spend them for mana.
#[test]
fn druids_repository_stores_charge_counters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DRUIDS_REPOSITORY, GRIZZLY_BEARS, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let r = s.find_on_battlefield(P0, &DRUIDS_REPOSITORY).unwrap();
    let s = settle(&attack(&s, P0, &[b, c], P1));
    let charge = CounterKind::Named("charge".into());
    assert_eq!(s.object(r).unwrap().counter(&charge), 2);
    let s = activate_for_mana(
        &s,
        P0,
        r,
        1,
        Payment {
            additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                r,
                charge.clone(),
                1,
            )])],
            ..Payment::default()
        },
        ManaType::Blue,
    )
    .unwrap();
    assert_eq!(s.object(r).unwrap().counter(&charge), 1);
}

/// Eaten by Spiders: the flier and its Equipment.
#[test]
fn eaten_by_spiders_destroys_the_flier_and_its_equipment() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .attached(P1, &BUTCHERS_CLEAVER, P1, &SERRA_ANGEL)
        .hand(P0, &[EATEN_BY_SPIDERS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EATEN_BY_SPIDERS,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &EATEN_BY_SPIDERS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &BUTCHERS_CLEAVER).is_none());
}

/// Grounded: loses flying.
#[test]
fn grounded_removes_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .attached(P0, &GROUNDED, P0, &SERRA_ANGEL)
        .build();
    let a = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(!s.has_keyword(a, Keyword::Flying));
}

/// Lair Delve: creature and land cards to hand, the rest to the bottom.
#[test]
fn lair_delve_takes_creatures_and_lands() {
    let s = Scenario::new()
        .hand(P0, &[LAIR_DELVE])
        .library(P0, &[GRIZZLY_BEARS, SHOCK, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let mut s = settle(&cast(&s, P0, &LAIR_DELVE, vec![], Payment::from_pool()));
    for _ in 0..3 {
        if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::ChooseCards { candidates, .. },
                    ..
                }) => {
                    let c = candidates.clone();
                    choose(&s, P0, c)
                }
                _ => break,
            };
        }
    }
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SHOCK).is_none());
}

/// Nettle Swine and Wildwood Geist and Yew Spirit and Wolfir Avenger:
/// bodies and abilities.
#[test]
fn green_bodies_and_abilities() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[NETTLE_SWINE, WILDWOOD_GEIST, YEW_SPIRIT, WOLFIR_AVENGER],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let n = s.find_on_battlefield(P0, &NETTLE_SWINE).unwrap();
    let g = s.find_on_battlefield(P0, &WILDWOOD_GEIST).unwrap();
    let y = s.find_on_battlefield(P0, &YEW_SPIRIT).unwrap();
    assert_eq!(stats(&s, n), (Some(4), Some(3)));
    assert_eq!(stats(&s, g), (Some(5), Some(5)), "during your turn");
    let i = ability_index(&s, y, "gets +X/+X");
    let s = settle(&activate(&s, P0, y, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, y), (Some(6), Some(6)));
    let s2 = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WILDWOOD_GEIST])
        .build();
    let g = s2.find_on_battlefield(P0, &WILDWOOD_GEIST).unwrap();
    assert_eq!(stats(&s2, g), (Some(3), Some(3)));
}

#[test]
fn wolfir_avenger_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[WOLFIR_AVENGER])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let w = s.find_on_battlefield(P0, &WOLFIR_AVENGER).unwrap();
    assert!(s.has_keyword(w, Keyword::Flash));
    let i = ability_index(&s, w, "Regenerate");
    let s = settle(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(w)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &WOLFIR_AVENGER).is_some());
}

/// Primal Surge: keeps going while you put permanents onto the battlefield.
#[test]
fn primal_surge_repeats_while_permanents_enter() {
    let s = Scenario::new()
        .hand(P0, &[PRIMAL_SURGE])
        .library(P0, &[GRIZZLY_BEARS, FOREST, SHOCK, MURDER])
        .mana(P0, ManaType::Green, 10)
        .build();
    let mut s = cast(&s, P0, &PRIMAL_SURGE, vec![], Payment::from_pool());
    for _ in 0..8 {
        s = if s.pending.is_some() {
            option(&s, P0, 1)
        } else if !s.stack.is_empty() {
            resolve_top(&s)
        } else {
            break;
        };
    }
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(
        s.find_on_battlefield(P0, &SHOCK).is_none(),
        "stops at a non-permanent"
    );
    assert!(s.find_on_battlefield(P0, &MURDER).is_none());
}

/// Rain of Thorns: one or more of artifact, enchantment, land.
#[test]
fn rain_of_thorns_destroys_each_chosen_target() {
    let s = Scenario::new()
        .hand(P0, &[RAIN_OF_THORNS])
        .battlefield(P1, &[SOL_RING, FOREST, PARALLEL_LIVES])
        .mana(P0, ManaType::Green, 6)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let card = s.find_in_hand(P0, &RAIN_OF_THORNS).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(ring), Target::Object(forest)])
            .payment(Payment::from_pool())
            .modes(vec![0, 2])
            .build(),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(
        s.find_on_battlefield(P1, &PARALLEL_LIVES).is_some(),
        "enchantment mode not chosen"
    );
}

/// Revenge of the Hunted: +6/+6, trample, everything must block; miracle.
#[test]
fn revenge_of_the_hunted_forces_blocks() {
    let s = Scenario::new()
        .hand(P0, &[REVENGE_OF_THE_HUNTED])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, DOOMED_TRAVELER])
        .mana(P0, ManaType::Green, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &REVENGE_OF_THE_HUNTED,
        vec![Target::Object(b)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, b), (Some(8), Some(8)));
    assert!(s.has_keyword(b, Keyword::Trample));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[b], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        try_declare_blocks(&s, P1, &[]).is_err(),
        "all able blockers must block"
    );
}

/// Sheltering Word, Snare the Skies, Somberwald Sage, Soul of the Harvest.
#[test]
fn small_green_spells_and_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SHELTERING_WORD, SNARE_THE_SKIES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHELTERING_WORD,
        vec![Target::Object(b)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(b, Keyword::Hexproof));
    assert_eq!(s.player(P0).life, 22);
    let s = settle(&cast(
        &s,
        P0,
        &SNARE_THE_SKIES,
        vec![Target::Object(b)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, b), (Some(3), Some(3)));
    assert!(s.has_keyword(b, Keyword::Reach));
    // Somberwald Sage: three mana, only for creature spells.
    let s = Scenario::new()
        .battlefield(P0, &[SOMBERWALD_SAGE])
        .hand(P0, &[SERRA_ANGEL, SHOCK])
        .build();
    let sage = s.find_on_battlefield(P0, &SOMBERWALD_SAGE).unwrap();
    let s = activate_for_mana(&s, P0, sage, 0, Payment::default(), ManaType::Green).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "creature spells only"
    );
    // Soul of the Harvest draws for nontoken creatures.
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_OF_THE_HARVEST])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 5)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Terrifying Presence, Triumph of Ferocity, Ulvenwald Tracker, Wild Defiance.
#[test]
fn ulvenwald_tracker_wild_defiance_and_triumph_of_ferocity() {
    // Ulvenwald Tracker: fights.
    let s = Scenario::new()
        .battlefield(P0, &[ULVENWALD_TRACKER, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let t = s.find_on_battlefield(P0, &ULVENWALD_TRACKER).unwrap();
    let a = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, t, "fights another target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            t,
            i,
            vec![Target::Object(a), Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // Wild Defiance: +3/+3 when targeted by your own instant.
    let s = Scenario::new()
        .battlefield(P0, &[WILD_DEFIANCE, GRIZZLY_BEARS])
        .hand(P0, &[SNARE_THE_SKIES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SNARE_THE_SKIES,
        vec![Target::Object(b)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, b), (Some(6), Some(6)), "+1/+1 and +3/+3");
    // Triumph of Ferocity: draws with the greatest power.
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .battlefield(P0, &[TRIUMPH_OF_FEROCITY, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = settle(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.player(P0).hand.len(), 2, "upkeep draw and draw step");
}

// ----- Descendants' Path -------------------------------------------------------

fn path_upkeep(top: OracleId) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[DESCENDANTS_PATH, GRIZZLY_BEARS])
        .library(P0, &[top, FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    resolve_top(&s)
}

fn bottom_name(s: &GameState) -> String {
    let id = *s.player(P0).library.last().unwrap();
    s.object(id).unwrap().card.name.clone()
}

/// Descendants' Path: a revealed creature card that shares a creature type
/// with a creature you control may be cast for free.
#[test]
fn descendants_path_casts_a_creature_sharing_a_type() {
    let s = path_upkeep(GRIZZLY_BEARS);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
    let card = find_in_library(&s, P0, &GRIZZLY_BEARS).expect("revealed Bears on top");
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 2);
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(bottom_name(&s), "Forest", "cast, so not put on the bottom");
}

/// Descendants' Path: declining to cast it puts it on the bottom (ruling).
#[test]
fn descendants_path_puts_an_uncast_card_on_the_bottom() {
    let s = path_upkeep(GRIZZLY_BEARS);
    let s = option(&s, P0, 0);
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 1);
    assert_eq!(bottom_name(&s), "Grizzly Bears");
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Descendants' Path: a card that shares no creature type, or isn't a
/// creature, goes to the bottom without a choice.
#[test]
fn descendants_path_bottoms_cards_that_do_not_qualify() {
    let angel = path_upkeep(SERRA_ANGEL);
    assert!(angel.pending.is_none());
    assert_eq!(bottom_name(&angel), "Serra Angel");
    let land = path_upkeep(PLAINS);
    assert!(land.pending.is_none());
    assert_eq!(bottom_name(&land), "Plains");
    assert_eq!(land.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 1);
}

/// P0 casts Terrifying Presence on `target`, then attacks P1 with Grizzly
/// Bears and Bear Cub, unblocked; P1's life after combat damage.
fn presence_then_attack(target_bears: bool, bolt_target_first: bool) -> i32 {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[TERRIFYING_PRESENCE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let target = if target_bears { bears } else { cub };
    let mut s = cast(
        &s,
        P0,
        &TERRIFYING_PRESENCE,
        vec![Target::Object(target)],
        Payment::from_pool(),
    );
    if bolt_target_first {
        s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        );
    }
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let attackers: Vec<ObjectId> = [bears, cub]
        .into_iter()
        .filter(|a| s.object(*a).is_some())
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    s.player(P1).life
}

/// Terrifying Presence: only the target creature's combat damage is dealt;
/// the other attacker's is prevented (rule 615.1a).
#[test]
fn terrifying_presence_prevents_combat_damage_from_creatures_other_than_the_target() {
    assert_eq!(presence_then_attack(true, false), 18);
}

/// Terrifying Presence ruling: if the target creature is an illegal target
/// as it tries to resolve, it doesn't resolve and no damage is prevented
/// (rule 608.2b).
#[test]
fn terrifying_presence_with_an_illegal_target_prevents_nothing() {
    assert_eq!(
        presence_then_attack(true, true),
        18,
        "the Cub's 2 damage is dealt"
    );
}

/// Blessings of Nature: "Distribute four +1/+1 counters among any number of
/// target creatures." Rules 107.1c / 115.6 / 601.2d: "any number" includes zero, whatever the total: it may be cast with no targets.
#[test]
fn blessings_of_nature_may_have_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[BLESSINGS_OF_NATURE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &BLESSINGS_OF_NATURE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &BLESSINGS_OF_NATURE).is_some(),
        "it resolved"
    );
    assert_eq!(plus(&s, b), 0);
}
