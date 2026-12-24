//! Behaviour tests for the blue Innistrad (ISD) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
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

#[test]
fn armored_skaab_mills_four() {
    let s = Scenario::new()
        .hand(P0, &[ARMORED_SKAAB])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(&s, P0, &ARMORED_SKAAB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

#[test]
fn battleground_geist_buffs_other_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEGROUND_GEIST, CHAPEL_GEIST, GRIZZLY_BEARS])
        .build();
    let g = s.find_on_battlefield(P0, &BATTLEGROUND_GEIST).unwrap();
    let c = s.find_on_battlefield(P0, &CHAPEL_GEIST).unwrap();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, g), (Some(3), Some(3)));
    assert_eq!(stats(&s, c), (Some(3), Some(3)));
    assert_eq!(stats(&s, b), (Some(2), Some(2)));
    assert!(s.has_keyword(g, Keyword::Flying));
}

/// Cackling Counterpart: a token copy of a creature you control; flashback.
#[test]
fn cackling_counterpart_copies_a_creature_and_flashes_back() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[CACKLING_COUNTERPART])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CACKLING_COUNTERPART,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.find_all_on_battlefield(P0, &SERRA_ANGEL).len(), 2);
    let card = s.find_in_graveyard(P0, &CACKLING_COUNTERPART).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(angel)], flashback()).unwrap());
    assert_eq!(s.find_all_on_battlefield(P0, &SERRA_ANGEL).len(), 3);
}

/// Curse of the Bloody Tome: the enchanted player mills two at their upkeep.
#[test]
fn curse_of_the_bloody_tome_mills_the_enchanted_player() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_THE_BLOODY_TOME])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CURSE_OF_THE_BLOODY_TOME,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Dream Twist: target player mills three; flashback.
#[test]
fn dream_twist_mills_and_has_flashback() {
    let s = Scenario::new()
        .hand(P0, &[DREAM_TWIST])
        .unknown_library(P1, 20)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &DREAM_TWIST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 3);
    let card = s.find_in_graveyard(P0, &DREAM_TWIST).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Player(P1)], flashback()).unwrap());
    assert_eq!(s.player(P1).graveyard.len(), 6);
}

/// Forbidden Alchemy: one of the top four to hand, the rest to the
/// graveyard.
#[test]
fn forbidden_alchemy_takes_one_of_four() {
    let s = Scenario::new()
        .hand(P0, &[FORBIDDEN_ALCHEMY])
        .library(P0, &[FOREST, ISLAND, PLAINS, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORBIDDEN_ALCHEMY,
        vec![],
        Payment::from_pool(),
    ));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    assert!(find_in_library(&s, P0, &MOUNTAIN).is_some());
}

/// Frightful Delusion: counters unless {1} is paid; the discard happens
/// either way.
#[test]
fn frightful_delusion_counters_and_makes_the_caster_discard() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS, SHOCK])
        .hand(P0, &[FRIGHTFUL_DELUSION])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let bears = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRIGHTFUL_DELUSION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    // P1 has no mana left to pay {1}.
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        pay(&s, P1, None)
    } else {
        s
    };
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "countered"
    );
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some(), "discarded");
}

#[test]
fn grasp_of_phantoms_tucks_a_creature_and_has_flashback() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[GRASP_OF_PHANTOMS])
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &GRASP_OF_PHANTOMS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(find_in_library(&s, P1, &GRIZZLY_BEARS).is_some());
    let card = s.find_in_graveyard(P0, &GRASP_OF_PHANTOMS).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(cub)], flashback()).unwrap());
    assert!(find_in_library(&s, P1, &BEAR_CUB).is_some());
}

#[test]
fn hysterical_blindness_shrinks_opposing_power_only() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[HYSTERICAL_BLINDNESS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &HYSTERICAL_BLINDNESS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, angel), (Some(0), Some(4)));
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
}

/// Invisible Stalker: hexproof and unblockable.
#[test]
fn invisible_stalker_is_hexproof_and_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[INVISIBLE_STALKER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let st = s.find_on_battlefield(P0, &INVISIBLE_STALKER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(st)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[st], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: st
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn lantern_spirit_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[LANTERN_SPIRIT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let l = s.find_on_battlefield(P0, &LANTERN_SPIRIT).unwrap();
    assert!(s.has_keyword(l, Keyword::Flying));
    let i = ability_index(&s, l, "Return this creature");
    let s = settle(&activate(&s, P0, l, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &LANTERN_SPIRIT).is_some());
}

/// Lost in the Mist: counters a spell and bounces a permanent.
#[test]
fn lost_in_the_mist_counters_and_bounces() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LOST_IN_THE_MIST])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let bears = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &LOST_IN_THE_MIST,
        vec![Target::Object(bears), Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Ludevic's Test Subject: five hatchling counters transform it into a 13/13.
#[test]
fn ludevics_test_subject_hatches() {
    let s = Scenario::new()
        .battlefield(P0, &[LUDEVICS_TEST_SUBJECT_LUDEVICS_ABOMINATION])
        .counters(
            P0,
            &LUDEVICS_TEST_SUBJECT_LUDEVICS_ABOMINATION,
            CounterKind::Named("hatchling".to_string()),
            3,
        )
        .mana(P0, ManaType::Blue, 4)
        .build();
    let t = s
        .find_on_battlefield(P0, &LUDEVICS_TEST_SUBJECT_LUDEVICS_ABOMINATION)
        .unwrap();
    assert!(s.has_keyword(t, Keyword::Defender));
    let i = ability_index(&s, t, "hatchling counter");
    let s = settle(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, t), "Ludevic's Test Subject", "four counters");
    let s = settle(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, t), "Ludevic's Abomination");
    assert_eq!(stats(&s, t), (Some(13), Some(13)));
    assert_eq!(
        s.object(t)
            .unwrap()
            .counter(&CounterKind::Named("hatchling".to_string())),
        0
    );
}

/// Makeshift Mauler: exile a creature card from your graveyard to cast it.
#[test]
fn makeshift_mauler_needs_a_creature_card_to_exile() {
    let s = Scenario::new()
        .hand(P0, &[MAKESHIFT_MAULER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    assert!(try_cast(&s, P0, &MAKESHIFT_MAULER, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .hand(P0, &[MAKESHIFT_MAULER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &MAKESHIFT_MAULER).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, id)
            .payment(Payment {
                additional: vec![AdditionalCost::Exile(bears)],
                ..Payment::from_pool()
            })
            .build(),
    ));
    assert!(s.find_on_battlefield(P0, &MAKESHIFT_MAULER).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

/// Memory's Journey: the target player shuffles up to three target cards
/// from their graveyard into their library.
#[test]
fn memorys_journey_shuffles_cards_into_the_library() {
    let s = Scenario::new()
        .hand(P0, &[MEMORYS_JOURNEY])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SHOCK, MURDER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let ids: Vec<_> = [GRIZZLY_BEARS, BEAR_CUB, SHOCK]
        .iter()
        .map(|c| s.find_in_graveyard(P0, c).unwrap())
        .collect();
    let mut targets = vec![Target::Player(P0)];
    targets.extend(ids.iter().map(|i| Target::Object(*i)));
    let s = settle(&cast(
        &s,
        P0,
        &MEMORYS_JOURNEY,
        targets,
        Payment::from_pool(),
    ));
    assert!(find_in_library(&s, P0, &GRIZZLY_BEARS).is_some());
    assert!(find_in_library(&s, P0, &BEAR_CUB).is_some());
    assert!(find_in_library(&s, P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &MURDER).is_some());
}

fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Mindshrieker: +X/+X where X is the milled card's mana value.
#[test]
fn mindshrieker_pumps_by_the_milled_cards_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDSHRIEKER])
        .library(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let m = s.find_on_battlefield(P0, &MINDSHRIEKER).unwrap();
    assert!(s.has_keyword(m, Keyword::Flying));
    let i = ability_index(&s, m, "mills a card");
    let s =
        settle(&activate(&s, P0, m, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, m), (Some(6), Some(6)));
    // Nothing to mill: X is 0.
    let s =
        settle(&activate(&s, P0, m, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, m), (Some(6), Some(6)));
}

/// Mirror-Mad Phantasm: shuffles itself in, then reveals until it finds
/// itself; everything revealed before it goes to the graveyard.
#[test]
fn mirror_mad_phantasm_digs_for_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRROR_MAD_PHANTASM])
        .library(P0, &[GRIZZLY_BEARS, SHOCK, MURDER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let m = s.find_on_battlefield(P0, &MIRROR_MAD_PHANTASM).unwrap();
    let i = ability_index(&s, m, "shuffles it into their library");
    let s = settle(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P0, "Mirror-Mad Phantasm"), 1);
    assert_eq!(
        s.player(P0).graveyard.len() + s.player(P0).library.len(),
        3,
        "every other card is in the library or revealed into the graveyard"
    );
}

#[test]
fn moon_heron_is_a_flying_spirit_bird() {
    let s = Scenario::new().battlefield(P0, &[MOON_HERON]).build();
    let h = s.find_on_battlefield(P0, &MOON_HERON).unwrap();
    assert!(s.has_keyword(h, Keyword::Flying));
    assert_eq!(stats(&s, h), (Some(3), Some(2)));
}

/// Murder of Crows: whenever another creature dies, you may loot.
#[test]
fn murder_of_crows_loots_when_another_creature_dies() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[MURDER_OF_CROWS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[MURDER])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    // The drawn Forest is the only card in hand: discarded with no choice.
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.player(P0).hand.is_empty());

    // Declined: nothing is drawn.
    let s = build();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(
            s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap(),
        )],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Rooftop Storm: Zombie creature spells may be cast for {0}.
#[test]
fn rooftop_storm_makes_zombie_spells_free() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOFTOP_STORM])
        .hand(P0, &[ABATTOIR_GHOUL, GRIZZLY_BEARS])
        .build();
    let free = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], free()).is_err());
    let s = settle(&cast(&s, P0, &ABATTOIR_GHOUL, vec![], free()));
    assert!(s.find_on_battlefield(P0, &ABATTOIR_GHOUL).is_some());
}

/// Runic Repetition: return an exiled card with flashback you own to hand.
#[test]
fn runic_repetition_returns_an_exiled_flashback_card() {
    let s = Scenario::new()
        .hand(P0, &[RUNIC_REPETITION])
        .exile(P0, &[DREAM_TWIST, GRIZZLY_BEARS])
        .exile(P1, &[DREAM_TWIST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let mine = exiled_owned_by(&s, P0);
    let twist = *mine
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Dream Twist")
        .unwrap();
    let bears = *mine.iter().find(|id| **id != twist).unwrap();
    let theirs = exiled_owned_by(&s, P1)[0];
    for bad in [bears, theirs] {
        assert!(
            try_cast(
                &s,
                P0,
                &RUNIC_REPETITION,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = settle(&cast(
        &s,
        P0,
        &RUNIC_REPETITION,
        vec![Target::Object(twist)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &DREAM_TWIST).is_some());
}

/// Selhoff Occultist: this or another creature dies: target player mills.
#[test]
fn selhoff_occultist_mills_when_any_creature_dies() {
    for victim in [GRIZZLY_BEARS, SELHOFF_OCCULTIST] {
        let s = Scenario::new()
            .battlefield(P0, &[SELHOFF_OCCULTIST, GRIZZLY_BEARS])
            .hand(P0, &[MURDER])
            .unknown_library(P1, 10)
            .mana(P0, ManaType::Black, 3)
            .build();
        let v = s.find_on_battlefield(P0, &victim).unwrap();
        let s = cast(
            &s,
            P0,
            &MURDER,
            vec![Target::Object(v)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = settle(&s);
        assert_eq!(s.player(P1).graveyard.len(), 1);
    }
}

/// Silent Departure: bounce a creature; flashback {4}{U}.
#[test]
fn silent_departure_bounces_and_flashes_back() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[SILENT_DEPARTURE])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SILENT_DEPARTURE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let card = s.find_in_graveyard(P0, &SILENT_DEPARTURE).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(cub)], flashback()).unwrap());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SILENT_DEPARTURE).is_none());
}

/// Skaab Ruinator: exile three creature cards from your graveyard as you
/// cast it; it can be cast from the graveyard.
#[test]
fn skaab_ruinator_exiles_three_creature_cards_and_casts_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SKAAB_RUINATOR])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL, SHOCK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let ids: Vec<ObjectId> = [GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL, SHOCK]
        .iter()
        .map(|c| s.find_in_graveyard(P0, c).unwrap())
        .collect();
    let pay = |picks: &[ObjectId]| Payment {
        additional: picks.iter().map(|i| AdditionalCost::Exile(*i)).collect(),
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &SKAAB_RUINATOR, vec![], pay(&ids[..2])).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &SKAAB_RUINATOR,
            vec![],
            pay(&[ids[0], ids[1], ids[3]])
        )
        .is_err(),
        "Shock isn't a creature card"
    );
    let s = settle(&cast(&s, P0, &SKAAB_RUINATOR, vec![], pay(&ids[..3])));
    let r = s.find_on_battlefield(P0, &SKAAB_RUINATOR).unwrap();
    assert!(s.has_keyword(r, Keyword::Flying));
    assert_eq!(exiled_owned_by(&s, P0).len(), 3);

    let s = Scenario::new()
        .graveyard(P0, &[SKAAB_RUINATOR, GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_graveyard(P0, &SKAAB_RUINATOR).unwrap();
    let picks: Vec<ObjectId> = [GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL]
        .iter()
        .map(|c| s.find_in_graveyard(P0, c).unwrap())
        .collect();
    let s = settle(&cast_from(&s, P0, card, vec![], pay(&picks)).unwrap());
    assert!(s.find_on_battlefield(P0, &SKAAB_RUINATOR).is_some());
}

/// Snapcaster Mage: flash; a graveyard instant or sorcery gains flashback.
#[test]
fn snapcaster_mage_gives_flashback_to_an_instant() {
    let s = Scenario::new()
        .hand(P0, &[SNAPCASTER_MAGE])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let _ = bears;
    let s = resolve_top(&cast(
        &s,
        P0,
        &SNAPCASTER_MAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(shock)]);
    let s = settle(&s);
    let s = settle(&cast_from(&s, P0, shock, vec![Target::Player(P1)], flashback()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_none(), "exiled");
}

/// Spectral Flight: +2/+2 and flying.
#[test]
fn spectral_flight_gives_plus_two_and_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SPECTRAL_FLIGHT, P0, &GRIZZLY_BEARS)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, b), (Some(4), Some(4)));
    assert!(s.has_keyword(b, Keyword::Flying));
}

/// Stitched Drake: exile a creature card from your graveyard to cast it.
#[test]
fn stitched_drake_needs_a_creature_card_to_exile() {
    let s = Scenario::new()
        .hand(P0, &[STITCHED_DRAKE])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    assert!(try_cast(&s, P0, &STITCHED_DRAKE, vec![], Payment::from_pool()).is_err());
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &STITCHED_DRAKE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Exile(bears)],
            ..Payment::from_pool()
        },
    ));
    let d = s.find_on_battlefield(P0, &STITCHED_DRAKE).unwrap();
    assert!(s.has_keyword(d, Keyword::Flying));
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Stitcher's Apprentice: make a Homunculus, then sacrifice a creature
/// (any, including the new token).
#[test]
fn stitchers_apprentice_makes_a_token_then_sacrifices_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[STITCHERS_APPRENTICE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let a = s.find_on_battlefield(P0, &STITCHERS_APPRENTICE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, a, "Homunculus");
    let s = settle(&activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P0, "Homunculus Token"), 1);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(named(&s, P0, "Homunculus Token"), 1);
}

/// Sturmgeist: P/T equal to the cards in your hand; draws on combat damage.
#[test]
fn sturmgeist_counts_cards_in_hand_and_draws_on_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[STURMGEIST])
        .hand(P0, &[SHOCK, SHOCK, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .build();
    let g = s.find_on_battlefield(P0, &STURMGEIST).unwrap();
    assert_eq!(stats(&s, g), (Some(3), Some(3)));
    let s = hit_unblocked(&s, g);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// Undead Alchemist: Zombie combat damage mills instead; opponent creature
/// cards milled become exiled and Zombies for you.
#[test]
fn undead_alchemist_mills_instead_of_damage_and_steals_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDEAD_ALCHEMIST])
        .library(P1, &[GRIZZLY_BEARS, SHOCK, BEAR_CUB, FOREST, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .build();
    let u = s.find_on_battlefield(P0, &UNDEAD_ALCHEMIST).unwrap();
    let s = hit_unblocked(&s, u);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 20, "mills instead of damage");
    // Four cards milled; the creature cards among them are exiled.
    assert_eq!(
        s.player(P1).graveyard.len() + exiled_owned_by(&s, P1).len(),
        4
    );
    assert_eq!(named(&s, P0, "Zombie Token"), 2, "Bears and Cub");
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
}

/// Civilized Scholar: loot; a discarded creature card untaps and transforms
/// it into Homicidal Brute, which turns back if it didn't attack.
#[test]
fn civilized_scholar_transforms_when_it_discards_a_creature() {
    for (top, transforms) in [(GRIZZLY_BEARS, true), (SHOCK, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[CIVILIZED_SCHOLAR_HOMICIDAL_BRUTE])
            .library(P0, &[top.clone(), FOREST])
            .build();
        let c = s
            .find_on_battlefield(P0, &CIVILIZED_SCHOLAR_HOMICIDAL_BRUTE)
            .unwrap();
        let i = ability_index(&s, c, "Draw a card, then discard");
        let s = settle(&activate(&s, P0, c, i, vec![], Payment::default()).unwrap());
        let s = if s.pending.is_some() {
            let drawn = s.find_in_hand(P0, &top).unwrap();
            choose(&s, P0, vec![drawn])
        } else {
            s
        };
        assert_eq!(face_name(&s, c) == "Homicidal Brute", transforms, "{top:?}");
        assert_eq!(s.object(c).unwrap().tapped, !transforms);
    }
    // The Brute taps and transforms back at your end step unless it attacked.
    let s = Scenario::new()
        .battlefield_transformed(P0, &[CIVILIZED_SCHOLAR_HOMICIDAL_BRUTE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = s
        .find_on_battlefield(P0, &CIVILIZED_SCHOLAR_HOMICIDAL_BRUTE)
        .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(face_name(&s, c), "Civilized Scholar");
    assert!(s.object(c).unwrap().tapped);
    let s = Scenario::new()
        .battlefield_transformed(P0, &[CIVILIZED_SCHOLAR_HOMICIDAL_BRUTE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = s
        .find_on_battlefield(P0, &CIVILIZED_SCHOLAR_HOMICIDAL_BRUTE)
        .unwrap();
    let s = settle(&hit_unblocked(&s, c));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(face_name(&s, c), "Homicidal Brute", "it attacked");
}

/// Deranged Assistant: {T}, mill a card: add {C}.
#[test]
fn deranged_assistant_mills_a_card_for_colorless_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[DERANGED_ASSISTANT])
        .hand(P0, &[GHOULCALLERS_BELL])
        .library(P0, &[SHOCK, FOREST])
        .build();
    let a = s.find_on_battlefield(P0, &DERANGED_ASSISTANT).unwrap();
    let s = activate(&s, P0, a, 0, vec![], Payment::default()).unwrap();
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some(), "milled");
    // Rule 605.1a: its cost moves a card from a library, so it isn't a mana
    // ability: it's on the stack, and pays for nothing being cast.
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    let s = settle(&cast(
        &s,
        P0,
        &GHOULCALLERS_BELL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GHOULCALLERS_BELL).is_some());
}

/// Back from the Brink: exile a creature card from your graveyard and pay
/// its mana cost (only with enough mana) to make a token copy of it.
#[test]
fn back_from_the_brink_copies_an_exiled_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[BACK_FROM_THE_BRINK])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let brink = s.find_on_battlefield(P0, &BACK_FROM_THE_BRINK).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let pay = || Payment {
        additional: vec![AdditionalCost::Exile(giant)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, brink, 0, vec![], pay()).is_err(),
        "{{3}}{{R}} with only three mana"
    );
    let s = Scenario::new()
        .battlefield(P0, &[BACK_FROM_THE_BRINK])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let brink = s.find_on_battlefield(P0, &BACK_FROM_THE_BRINK).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = activate(
        &s,
        P0,
        brink,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Exile(giant)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    let s = resolve_top(&s);
    let token = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Hill Giant")
    );
}

/// Rule 701.17d: with several cards milled, X is the sum.
#[test]
fn mindshrieker_adds_up_several_milled_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDSHRIEKER, BRUVAC_THE_GRANDILOQUENT])
        .library(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let m = s.find_on_battlefield(P0, &MINDSHRIEKER).unwrap();
    let i = ability_index(&s, m, "mills a card");
    let s =
        settle(&activate(&s, P0, m, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, m), (Some(8), Some(8)));
}
