//! Behaviour tests for the red Hour of Devastation (HOU) cards, each
//! checked against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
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

fn minus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

fn cycle(s: &GameState, player: PlayerId, card: ObjectId) -> GameState {
    let i = ability_index(s, card, "Cycling");
    settle(&activate(s, player, card, i, vec![], Payment::from_pool()).unwrap())
}

fn desert() -> CardDefinition {
    CardDefinition::land(OracleId::new("hou-r-desert"), "Test Desert").with_subtypes(&["Desert"])
}

// ----- Blur of Blades ----------------------------------------------------------------------

#[test]
fn blur_of_blades_marks_a_creature_and_hurts_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[BLUR_OF_BLADES])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &BLUR_OF_BLADES,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(minus(&s, angel), 1);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Burning-Fist Minotaur ---------------------------------------------------------------

#[test]
fn burning_fist_minotaur_discards_to_grow() {
    let s = Scenario::new()
        .battlefield(P0, &[BURNING_FIST_MINOTAUR])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let minotaur = s.find_on_battlefield(P0, &BURNING_FIST_MINOTAUR).unwrap();
    assert!(s.has_keyword(minotaur, Keyword::FirstStrike));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, minotaur, "Discard a card");
    let s = settle(
        &activate(
            &s,
            P0,
            minotaur,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(stats(&s, minotaur), (Some(4), Some(1)));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

// ----- Chandra's Defeat --------------------------------------------------------------------

#[test]
fn chandras_defeat_hits_red_creatures_and_planeswalkers_only() {
    let s = Scenario::new()
        .hand(P0, &[CHANDRAS_DEFEAT])
        .battlefield(P1, &[DEFIANT_KHENRA, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let khenra = s.find_on_battlefield(P1, &DEFIANT_KHENRA).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CHANDRAS_DEFEAT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &CHANDRAS_DEFEAT,
        vec![Target::Object(khenra)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &DEFIANT_KHENRA).is_some());
    assert!(s.pending.is_none(), "not a Chandra: no loot");
}

/// "If that permanent is a Chandra planeswalker, you may discard a card. If
/// you do, draw a card."
#[test]
fn chandras_defeat_may_loot_when_it_hits_a_chandra() {
    for discard in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[CHANDRAS_DEFEAT, FOREST])
            .battlefield(P1, &[CHANDRA_NALAAR])
            .library(P0, &[MOUNTAIN])
            .mana(P0, ManaType::Red, 1)
            .build();
        let chandra = s.find_on_battlefield(P1, &CHANDRA_NALAAR).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CHANDRAS_DEFEAT,
            vec![Target::Object(chandra)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P1, &CHANDRA_NALAAR).is_none() || s.pending.is_some());
        let s = if discard {
            let forest = s.find_in_hand(P0, &FOREST).unwrap();
            choose(&s, P0, vec![forest])
        } else {
            choose(&s, P0, vec![])
        };
        assert_eq!(s.find_in_hand(P0, &MOUNTAIN).is_some(), discard);
        assert_eq!(s.find_in_graveyard(P0, &FOREST).is_some(), discard);
    }
}

// ----- Chaos Maw ---------------------------------------------------------------------------

#[test]
fn chaos_maw_deals_three_to_each_other_creature() {
    let s = Scenario::new()
        .hand(P0, &[CHAOS_MAW])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 7)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(&s, P0, &CHAOS_MAW, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.object(angel).unwrap().damage, 3);
    let maw = s.find_on_battlefield(P0, &CHAOS_MAW).unwrap();
    assert_eq!(s.object(maw).unwrap().damage, 0, "other creatures only");
}

// ----- Defiant Khenra ----------------------------------------------------------------------

#[test]
fn defiant_khenra_is_a_two_two() {
    let s = Scenario::new().battlefield(P0, &[DEFIANT_KHENRA]).build();
    let id = s.find_on_battlefield(P0, &DEFIANT_KHENRA).unwrap();
    assert_eq!(stats(&s, id), (Some(2), Some(2)));
}

// ----- Fervent Paincaster ------------------------------------------------------------------

/// Fervent Paincaster: "{T}: 1 damage to target player or planeswalker.
/// {T}, Exert this creature: 1 damage to target creature."
#[test]
fn fervent_paincaster_pings_players_and_exerts_for_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FERVENT_PAINCASTER])
        .battlefield(P1, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let caster = s.find_on_battlefield(P0, &FERVENT_PAINCASTER).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ping = ability_index(&s, caster, "target player or planeswalker");
    assert!(
        activate(
            &s,
            P0,
            caster,
            ping,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let hit = settle(
        &activate(
            &s,
            P0,
            caster,
            ping,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(hit.player(P1).life, 19);
    let exert = ability_index(&s, caster, "Exert this creature");
    let s = settle(
        &activate(
            &s,
            P0,
            caster,
            exert,
            vec![Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    // Exerted: it doesn't untap during your next untap step.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(caster).unwrap().tapped);
}

// ----- Gilded Cerodon ----------------------------------------------------------------------

#[test]
fn gilded_cerodon_stops_a_blocker_with_a_desert() {
    let run = |with_desert: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[GILDED_CERODON])
            .battlefield(P1, &[GRIZZLY_BEARS]);
        if with_desert {
            sc = sc.permanent(P0, desert());
        }
        let s = sc.build();
        let cerodon = s.find_on_battlefield(P0, &GILDED_CERODON).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[cerodon], P1);
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            settle(&choose_targets(&s, P0, vec![Target::Object(bears)]))
        } else {
            s
        };
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: cerodon,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!run(true), "can't block with a Desert");
    assert!(run(false));
}

// ----- Granitic Titan ----------------------------------------------------------------------

#[test]
fn granitic_titan_has_menace_and_cycles() {
    let s = Scenario::new().battlefield(P0, &[GRANITIC_TITAN]).build();
    let id = s.find_on_battlefield(P0, &GRANITIC_TITAN).unwrap();
    assert!(s.has_keyword(id, Keyword::Menace));
    let s = Scenario::new()
        .hand(P0, &[GRANITIC_TITAN])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &GRANITIC_TITAN).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Hazoret's Undying Fury --------------------------------------------------------------

/// Hazoret's Undying Fury: shuffle, exile the top four, cast any number of
/// spells with mana value 5 or less from among them free; lands don't untap.
#[test]
fn hazorets_undying_fury_casts_free_spells_from_the_top_and_freezes_lands() {
    let s = Scenario::new()
        .hand(P0, &[HAZORETS_UNDYING_FURY])
        .battlefield_tapped(P0, &[MOUNTAIN])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Red, 6)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAZORETS_UNDYING_FURY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 4, "the top four were exiled");
    let exiled_bolts = s
        .exile
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Lightning Bolt")
        .count();
    // Cast every Bolt offered, for free (the Forest isn't a spell).
    let mut s = s;
    let mut bolts = 0;
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, .. },
        ..
    }) = s.pending.clone()
    {
        s = cast_from(&s, P0, cards[0], vec![Target::Player(P1)], free()).unwrap();
        bolts += 1;
    }
    let s = settle(&s);
    assert_eq!(bolts, exiled_bolts);
    assert_eq!(s.player(P1).life, 20 - 3 * bolts as i32);
    // Lands you control don't untap during your next untap step.
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert!(s.object(mountain).unwrap().tapped);
}

/// Each spell cast this way must have mana value 5 or less: a six-drop among
/// the exiled cards isn't offered, and lands aren't cast.
#[test]
fn hazorets_undying_fury_offers_only_spells_with_mana_value_five_or_less() {
    let s = Scenario::new()
        .hand(P0, &[HAZORETS_UNDYING_FURY])
        .library(
            P0,
            &[
                ANGEL_OF_THE_GOD_PHARAOH,
                SERRA_ANGEL,
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAZORETS_UNDYING_FURY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 4);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a cast choice, got {:?}", s.pending)
    };
    let find = |name: &str| {
        cards
            .iter()
            .copied()
            .find(|c| s.object(*c).unwrap().card.name == name)
    };
    // Mana value 6 can't be cast this way, so it isn't offered (rule
    // 601.3); mana value 5 can.
    assert!(find("Angel of the God-Pharaoh").is_none(), "not offered");
    let big = s
        .exile
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.name == "Angel of the God-Pharaoh")
        .expect("the exiled six-drop");
    assert!(
        cast_from(&s, P0, big, vec![], free()).is_err(),
        "a mana value 6 spell can't be cast"
    );
    let serra = find("Serra Angel").unwrap();
    assert!(
        cast_from(&s, P0, serra, vec![], free()).is_ok(),
        "mana value 5"
    );
}

// ----- Hour of Devastation -----------------------------------------------------------------

/// Hour of Devastation: all creatures lose indestructible until end of turn;
/// 5 damage to each creature and each non-Bolas planeswalker.
#[test]
fn hour_of_devastation_overrides_indestructible_and_hits_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[HOUR_OF_DEVASTATION])
        .battlefield(P0, &[SERAPH_OF_THE_SUNS, GIDEON_OF_THE_TRIALS])
        .battlefield(P1, &[GRIZZLY_BEARS, LILIANA_DEATHS_MAJESTY])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &HOUR_OF_DEVASTATION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &SERAPH_OF_THE_SUNS).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &GIDEON_OF_THE_TRIALS).is_some());
    assert!(s.find_in_graveyard(P1, &LILIANA_DEATHS_MAJESTY).is_some());
}

// ----- Imminent Doom -----------------------------------------------------------------------

/// Imminent Doom: enters with a doom counter; whenever you cast a spell with
/// mana value equal to the doom counters, it deals that much damage to any
/// target; then another doom counter.
#[test]
fn imminent_doom_deals_damage_for_a_matching_spell_and_grows() {
    let s = Scenario::new()
        .hand(P0, &[IMMINENT_DOOM, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &IMMINENT_DOOM, vec![], Payment::from_pool()));
    let doom = s.find_on_battlefield(P0, &IMMINENT_DOOM).unwrap();
    let counter = CounterKind::Named("doom".into());
    assert_eq!(s.object(doom).unwrap().counter(&counter), 1);
    // A mana value 1 spell: 1 damage, then two counters.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 16, "1 from Doom, 3 from the Bolt");
    assert_eq!(s.object(doom).unwrap().counter(&counter), 2);
    // The Bears (mana value 2) match now; another mana value doesn't.
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.object(doom).unwrap().counter(&counter), 3);
}

#[test]
fn imminent_doom_ignores_a_spell_that_does_not_match() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMINENT_DOOM])
        .counters(P0, &IMMINENT_DOOM, CounterKind::Named("doom".into()), 1)
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20);
}

// ----- Inferno Jet -------------------------------------------------------------------------

#[test]
fn inferno_jet_hits_an_opponent_or_planeswalker_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[INFERNO_JET])
        .battlefield(P1, &[CHANDRA_NALAAR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INFERNO_JET,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &INFERNO_JET,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &INFERNO_JET,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 14);
    let s = Scenario::new()
        .hand(P0, &[INFERNO_JET])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &INFERNO_JET).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Magmaroth ---------------------------------------------------------------------------

#[test]
fn magmaroth_shrinks_each_upkeep_and_recovers_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGMAROTH])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .counters(P0, &MAGMAROTH, CounterKind::MinusOneMinusOne, 2)
        .build();
    let id = s.find_on_battlefield(P0, &MAGMAROTH).unwrap();
    assert_eq!(stats(&s, id), (Some(3), Some(3)));
    // A creature spell doesn't remove a counter.
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(minus(&s, id), 2);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(minus(&s, id), 1);
}

#[test]
fn magmaroth_gets_a_counter_at_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGMAROTH])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield(P0, &MAGMAROTH).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = settle(&resolve_top(&s));
    assert_eq!(minus(&s, id), 1);
}

// ----- Open Fire ---------------------------------------------------------------------------

#[test]
fn open_fire_deals_three_to_any_target() {
    let s = Scenario::new()
        .hand(P0, &[OPEN_FIRE, OPEN_FIRE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &OPEN_FIRE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = settle(&cast(
        &s,
        P0,
        &OPEN_FIRE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

// ----- Puncturing Blow ---------------------------------------------------------------------

#[test]
fn puncturing_blow_exiles_a_creature_it_kills() {
    let s = Scenario::new()
        .hand(P0, &[PUNCTURING_BLOW])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &PUNCTURING_BLOW,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none(), "exiled");
}

// ----- Sand Strangler ----------------------------------------------------------------------

#[test]
fn sand_strangler_may_deal_three_with_a_desert() {
    let run = |with_desert: bool, answer: usize| {
        let mut sc = Scenario::new()
            .hand(P0, &[SAND_STRANGLER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 4);
        if with_desert {
            sc = sc.card_in_graveyard(P0, desert());
        }
        let s = sc.build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(&s, P0, &SAND_STRANGLER, vec![], Payment::from_pool()));
        if !with_desert {
            return (s.pending.is_none() && s.stack.is_empty(), false);
        }
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
        let s = option(&s, P0, answer);
        (true, s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some())
    };
    assert_eq!(run(false, 1), (true, false), "no Desert: no trigger");
    assert_eq!(run(true, 1), (true, true));
    assert_eq!(run(true, 0), (true, false));
}

// ----- Thorned Moloch ----------------------------------------------------------------------

#[test]
fn thorned_moloch_has_first_strike_only_while_attacking() {
    let s = Scenario::new().battlefield(P0, &[THORNED_MOLOCH]).build();
    let moloch = s.find_on_battlefield(P0, &THORNED_MOLOCH).unwrap();
    assert!(!s.has_keyword(moloch, Keyword::FirstStrike));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[moloch], P1);
    assert!(s.has_keyword(moloch, Keyword::FirstStrike));
    assert_eq!(stats(&s, moloch), (Some(2), Some(2)));
}

#[test]
fn thorned_moloch_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[THORNED_MOLOCH])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let moloch = s.find_on_battlefield(P0, &THORNED_MOLOCH).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, moloch), (Some(3), Some(3)));
}

// ----- Zealot of the God-Pharaoh -----------------------------------------------------------

#[test]
fn zealot_of_the_god_pharaoh_burns_an_opponent_or_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[ZEALOT_OF_THE_GOD_PHARAOH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let zealot = s
        .find_on_battlefield(P0, &ZEALOT_OF_THE_GOD_PHARAOH)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, zealot, "2 damage");
    assert!(
        activate(
            &s,
            P0,
            zealot,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        activate(
            &s,
            P0,
            zealot,
            i,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            zealot,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
}

// ----- Exert as it attacks (rule 701.43d) -----

/// Khenra Scrapper (menace): exerted, +2/+0.
#[test]
fn khenra_scrapper_exerts_for_plus_two_zero() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[KHENRA_SCRAPPER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &KHENRA_SCRAPPER).unwrap();
    assert!(s.has_keyword(id, Keyword::Menace));
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(3)));
    assert!(s.object(id).unwrap().tapped);
}

// ----- Eternalize (rule 702.129) and afflict (rule 702.130) -----

/// Manticore Eternal: afflict 3.
#[test]
fn manticore_eternal_afflicts_three() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[MANTICORE_ETERNAL])
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &MANTICORE_ETERNAL).unwrap();
    let blocker = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_top(&block(&s, P1, blocker, id));
    assert_eq!(s.player(P1).life, 17);
}

/// Earthshaker Khenra (haste): entering, a creature with power at most its
/// power can't block this turn; the eternalized 4/4 reaches power 4.
#[test]
fn earthshaker_khenra_stops_a_smaller_blocker() {
    let s = Scenario::new()
        .hand(P0, &[EARTHSHAKER_KHENRA])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTHSHAKER_KHENRA,
        vec![],
        Payment::from_pool(),
    ));
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let id = s.find_on_battlefield(P0, &EARTHSHAKER_KHENRA).unwrap();
    assert!(s.has_keyword(id, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[id], P1);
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
                    attacker: id
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Frontline Devastator: afflict 2; {1}{R}: +1/+0.
#[test]
fn frontline_devastator_firebreathes() {
    let s = Scenario::new()
        .battlefield(P0, &[FRONTLINE_DEVASTATOR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let id = s.find_on_battlefield(P0, &FRONTLINE_DEVASTATOR).unwrap();
    let i = ability_index(&s, id, "{1}{R}:");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(id), Some(4));
}

/// Manticore Eternal attacks each combat if able.
#[test]
fn manticore_eternal_must_attack() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[MANTICORE_ETERNAL])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Neheb, the Eternal: afflict 3; at the beginning of your postcombat main
/// phase, add {R} for each 1 life your opponents lost this turn.
#[test]
fn neheb_the_eternal_adds_red_for_life_lost() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[NEHEB_THE_ETERNAL])
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &NEHEB_THE_ETERNAL).unwrap();
    let blocker = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_top(&block(&s, P1, blocker, id));
    assert_eq!(s.player(P1).life, 17);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.total(), 3);
}

/// Wildfire Eternal: afflict 4; attacking unblocked, you may cast an
/// instant or sorcery from your hand without paying its mana cost.
#[test]
fn wildfire_eternal_casts_free_when_unblocked() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[WILDFIRE_ETERNAL])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[SHOCK])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &WILDFIRE_ETERNAL).unwrap();
    let blocker = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = resolve_top(&block(&s, P1, blocker, id));
    assert_eq!(blocked.player(P1).life, 16);
    let s = resolve_top(&act(&s, GameAction::declare_blockers(P1, vec![]).build()));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Rule 716.3a: an Adventure is an instant or sorcery spell, though the card
/// is a creature card.
#[test]
fn wildfire_eternal_casts_an_adventure() {
    let s = Scenario::new()
        .battlefield(P0, &[WILDFIRE_ETERNAL])
        .hand(P0, &[BONECRUSHER_GIANT_STOMP])
        .step(Step::DeclareAttackers)
        .build();
    let id = s.find_on_battlefield(P0, &WILDFIRE_ETERNAL).unwrap();
    let giant = s.find_in_hand(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = resolve_top(&s);
    assert_eq!(castable_now(&s), [giant]);
    let free = Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, giant, vec![], free.clone()).is_err());
    let life = s.player(P1).life;
    let s = cast_adventure(&s, P0, giant, vec![Target::Player(P1)], free).unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, life - 2);
}
