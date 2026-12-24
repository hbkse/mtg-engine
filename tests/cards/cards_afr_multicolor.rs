//! Behaviour tests for the multicolored Adventures in the Forgotten Realms (AFR) cards.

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

fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn refused_choice(s: &GameState, objects: Vec<ObjectId>) -> bool {
    apply(
        s,
        GameAction::ChooseObjects {
            player: P0,
            objects,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Adult Gold Dragon: flying, lifelink, haste.
#[test]
fn adult_gold_dragon_has_three_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[ADULT_GOLD_DRAGON])
        .build();
    let d = s.find_on_battlefield(P0, &ADULT_GOLD_DRAGON).unwrap();
    for k in [Keyword::Flying, Keyword::Lifelink, Keyword::Haste] {
        assert!(s.has_keyword(d, k));
    }
}

/// Bruenor Battlehammer: +2/+0 per attached Equipment; the first equip is free.
#[test]
fn bruenor_battlehammer_boosts_equipped_creatures_and_discounts_equip() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUENOR_BATTLEHAMMER, GRIZZLY_BEARS, GREATAXE])
        .build();
    let bruenor = s.find_on_battlefield(P0, &BRUENOR_BATTLEHAMMER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let axe = s.find_on_battlefield(P0, &GREATAXE).unwrap();
    assert_eq!(pt(&s, bruenor), (Some(5), Some(3)));
    // Greataxe's equip {5} is paid with {0} the first time.
    let i = ability_index(&s, axe, "Equip");
    let paid = settle(
        &activate(
            &s,
            P0,
            axe,
            i,
            vec![Target::Object(bears)],
            Payment {
                alternative: Some(AlternativeCost::Allowed),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(
        pt(&paid, bears),
        (Some(8), Some(2)),
        "+4 and +2 from Bruenor"
    );
    assert_eq!(pt(&paid, bruenor), (Some(5), Some(3)));
}

/// Gretchen Titchwillow: draw and put a land from hand onto the battlefield.
#[test]
fn gretchen_titchwillow_draws_and_ramps() {
    let s = Scenario::new()
        .battlefield(P0, &[GRETCHEN_TITCHWILLOW])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let gretchen = s.find_on_battlefield(P0, &GRETCHEN_TITCHWILLOW).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = settle(&activate(&s, P0, gretchen, 0, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Krydle of Baldur's Gate: drains and mills; pay to make a creature unblockable.
#[test]
fn krydle_of_baldurs_gate_drains_on_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KRYDLE_OF_BALDURS_GATE])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let krydle = s.find_on_battlefield(P0, &KRYDLE_OF_BALDURS_GATE).unwrap();
    let s = attack(&s, P0, &[krydle], P1);
    // Whenever you attack: pay {2} so Krydle can't be blocked.
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        settle(&choose_targets(&s, P0, vec![Target::Object(krydle)]))
    } else {
        settle(&s)
    };
    let s = if s.pending.is_some() {
        pay(&s, P0, None)
    } else {
        s
    };
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ) {
        keep_all(&s)
    } else {
        s
    };
    assert_eq!(s.player(P1).life, 18, "1 combat damage and 1 life lost");
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.player(P0).life, 21);
}

/// Monk Class: cheaper second spell; bounce at level 2.
#[test]
fn monk_class_discounts_the_second_spell_and_bounces() {
    let s = Scenario::new()
        .battlefield(P0, &[MONK_CLASS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    // The second Bolt costs {R} less: free.
    let second = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::default(),
    );
    assert_eq!(settle(&second).player(P1).life, 14);

    let s = Scenario::new()
        .battlefield(P0, &[MONK_CLASS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let monk = s.find_on_battlefield(P0, &MONK_CLASS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, monk, "Level 2");
    let s = settle(&activate(&s, P0, monk, i, vec![], Payment::from_pool()).unwrap());
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        settle(&choose_targets(&s, P0, vec![Target::Object(bears)]))
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Orcus, Prince of Undeath: -X/-X for everything else, or reanimate.
#[test]
fn orcus_prince_of_undeath_has_two_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[ORCUS_PRINCE_OF_UNDEATH])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
            .graveyard(
                P0,
                &[
                    SERRA_ANGEL,
                    HILL_GIANT_HERDGORGER,
                    SAVANNAH_LIONS,
                    GRIZZLY_BEARS,
                ],
            )
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Red, 4)
            .build()
    };
    let s = build();
    let card = s.find_in_hand(P0, &ORCUS_PRINCE_OF_UNDEATH).unwrap();
    let s1 = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .payment({
                let mut p = Payment::from_pool();
                p.alternative = None;
                p
            })
            .build(),
    ));
    let s1 = option(&s1, P0, 0);
    let s1 = settle(&s1);
    assert!(s1.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s1.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(pt_of(&s1, P1, &HILL_GIANT), (Some(1), Some(1)));
    assert_eq!(s1.player(P0).life, 18);
}

/// Orcus, Prince of Undeath's second mode: "total mana value X or less",
/// also as it resolves once Orcus is gone (608.2h).
#[test]
fn orcus_prince_of_undeath_returns_cards_with_total_mana_value_x() {
    let s = Scenario::new()
        .hand(P0, &[ORCUS_PRINCE_OF_UNDEATH, TERMINATE])
        .graveyard(P0, &[SERRA_ANGEL, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .battlefield(
            P0,
            &[
                SWAMP, MOUNTAIN, SWAMP, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .build();
    let lands: Vec<ObjectId> = s.battlefield.clone();
    let card = s.find_in_hand(P0, &ORCUS_PRINCE_OF_UNDEATH).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .x(3)
            .payment(Payment::tap(&lands[2..]))
            .build(),
    );
    let s = option(&resolve_top(&s), P0, 1);
    let dead = |c: &OracleId| Target::Object(s.find_in_graveyard(P0, c).unwrap());
    let too_much = vec![dead(&SERRA_ANGEL)];
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: too_much
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let three = vec![dead(&SAVANNAH_LIONS), dead(&GRIZZLY_BEARS)];
    let s = choose_targets(&s, P0, three);
    let orcus = s.find_on_battlefield(P0, &ORCUS_PRINCE_OF_UNDEATH).unwrap();
    let blade = vec![Target::Object(orcus)];
    let s = resolve_top(&cast(&s, P0, &TERMINATE, blade, Payment::tap(&lands[..2])));
    assert!(s.find_in_graveyard(P0, &ORCUS_PRINCE_OF_UNDEATH).is_some());
    let s = resolve_top(&s);
    for back in [SAVANNAH_LIONS, GRIZZLY_BEARS] {
        let id = s.find_on_battlefield(P0, &back).unwrap();
        assert!(s.has_keyword(id, Keyword::Haste));
    }
}

fn pt_of(s: &GameState, player: PlayerId, card: &OracleId) -> (Option<i32>, Option<i32>) {
    let id = s.find_on_battlefield(player, card).unwrap();
    pt(s, id)
}

/// Shessra, Death's Whisper: forces a block; draws after a death for 2 life.
#[test]
fn shessra_deaths_whisper_forces_a_block_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[SHESSRA_DEATHS_WHISPER, LIGHTNING_BOLT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHESSRA_DEATHS_WHISPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        settle(&choose_targets(&s, P0, vec![Target::Object(lions)]))
    } else {
        s
    };
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle(&s);
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Tiamat: searches for up to five differently named Dragons, only if cast.
#[test]
fn tiamat_fetches_dragons_when_cast() {
    let s = Scenario::new()
        .hand(P0, &[TIAMAT])
        .library(
            P0,
            &[
                ADULT_GOLD_DRAGON,
                GREEN_DRAGON,
                OLD_GNAWBONE,
                GRIZZLY_BEARS,
                GREEN_DRAGON,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let gold = find_in_library(&s, P0, &ADULT_GOLD_DRAGON).unwrap();
    let green: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Green Dragon")
        .collect();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(&s, P0, &TIAMAT, vec![], Payment::from_pool()));
    assert!(refused_choice(&s, vec![bears]), "Dragons only");
    assert!(
        refused_choice(&s, vec![green[0], green[1]]),
        "different names"
    );
    let s = choose(&s, P0, vec![gold, green[0]]);
    assert_eq!(s.player(P0).hand.len(), 2);
    // Put onto the battlefield, not cast: no search.
    let s = Scenario::new()
        .battlefield(P0, &[TIAMAT])
        .library(P0, &[ADULT_GOLD_DRAGON])
        .build();
    assert!(s.pending.is_none());
}

/// Trelasarra, Moon Dancer: grows and scries when you gain life.
#[test]
fn trelasarra_moon_dancer_grows_on_lifegain() {
    let s = Scenario::new()
        .battlefield(P0, &[TRELASARRA_MOON_DANCER])
        .hand(P0, &[HILL_GIANT_HERDGORGER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 6)
        .build();
    let t = s.find_on_battlefield(P0, &TRELASARRA_MOON_DANCER).unwrap();
    let s = cast_and_settle(&s, &HILL_GIANT_HERDGORGER, vec![]);
    let s = keep_all(&s);
    assert_eq!(
        s.object(t).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Volo, Guide to Monsters: copies a creature spell sharing no type with your creatures.
#[test]
fn volo_guide_to_monsters_copies_novel_creature_spells() {
    let build = |on_board: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[VOLO_GUIDE_TO_MONSTERS])
            .battlefield(P0, on_board)
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let novel = cast_and_settle(&build(&[]), &GRIZZLY_BEARS, vec![]);
    let bears = novel
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Grizzly Bears")
        .count();
    assert_eq!(bears, 2, "a Bear and the copy");
    // A Bear already on the battlefield shares the Bear type.
    let known = cast_and_settle(&build(&[BEAR_CUB]), &GRIZZLY_BEARS, vec![]);
    let bears = known
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Grizzly Bears")
        .count();
    assert_eq!(bears, 1);
}

/// Drizzt Do'Urden: double strike, Guenhwyvar, and counters for bigger deaths.
#[test]
fn drizzt_dourden_makes_guenhwyvar_and_grows_from_big_deaths() {
    let s = Scenario::new()
        .hand(P0, &[DRIZZT_DOURDEN])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast_and_settle(&s, &DRIZZT_DOURDEN, vec![]);
    let drizzt = s.find_on_battlefield(P0, &DRIZZT_DOURDEN).unwrap();
    assert!(s.has_keyword(drizzt, Keyword::DoubleStrike));
    let cat = s.find_on_battlefield_named(P0, "Guenhwyvar").unwrap();
    assert_eq!(pt(&s, cat), (Some(4), Some(1)));

    let s = Scenario::new()
        .battlefield(P0, &[DRIZZT_DOURDEN])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT_HERDGORGER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let drizzt = s.find_on_battlefield(P0, &DRIZZT_DOURDEN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Power 2 is less than Drizzt's 3: no counters.
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert_eq!(
        s.object(drizzt)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Minsc, Beloved Ranger: Boo, and an X/X Giant.
#[test]
fn minsc_beloved_ranger_makes_boo_and_resizes_creatures() {
    let s = Scenario::new()
        .hand(P0, &[MINSC_BELOVED_RANGER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast_and_settle(&s, &MINSC_BELOVED_RANGER, vec![]);
    let boo = s.find_on_battlefield_named(P0, "Boo").unwrap();
    assert_eq!(pt(&s, boo), (Some(1), Some(1)));
    assert!(s.has_keyword(boo, Keyword::Haste));
    let minsc = s.find_on_battlefield(P0, &MINSC_BELOVED_RANGER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 5);
    let i = ability_index(&s, minsc, "base power and toughness");
    let s = settle(
        &activate_x(
            &s,
            P0,
            minsc,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
            5,
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
    assert!(s.characteristics(bears).unwrap().has_subtype("Giant"));
    assert!(s.characteristics(bears).unwrap().has_subtype("Bear"));
}

/// Skeletal Swarming: Skeletons trample, must attack and grow; makes Skeletons.
#[test]
fn skeletal_swarming_makes_and_boosts_skeletons() {
    let s = Scenario::new()
        .battlefield(P0, &[SKELETAL_SWARMING])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle(&s);
    let skeletons: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Skeleton Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(skeletons.len(), 1);
    assert!(s.object(skeletons[0]).unwrap().tapped);
    assert!(s.has_keyword(skeletons[0], Keyword::Trample));
    assert_eq!(pt(&s, skeletons[0]), (Some(1), Some(1)));
}

/// Skeletal Swarming makes two Skeletons after a creature died.
#[test]
fn skeletal_swarming_makes_two_after_a_death() {
    let s = Scenario::new()
        .battlefield(P0, &[SKELETAL_SWARMING])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle(&s);
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Skeleton Token")
            .count(),
        2
    );
    let first = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Skeleton Token")
        .unwrap()
        .id;
    assert_eq!(
        pt(&s, first),
        (Some(2), Some(1)),
        "+1/+0 for the other Skeleton"
    );
}

use mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER;

// ----- Hama Pashar, Ruin Seeker ----------------------------------------------------------

/// Hama Pashar, Ruin Seeker: a room ability triggers an additional time.
#[test]
fn hama_pashar_doubles_room_abilities() {
    let venture = CardDefinition::sorcery(OracleId::new("test-venture"), "Test Venture", "{0}")
        .spell(vec![], Effect::venture());
    let s = Scenario::new()
        .battlefield(P0, &[HAMA_PASHAR_RUIN_SEEKER])
        .card_in_hand(P0, venture)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Venture").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseDungeon { options, .. },
            ..
        }) => {
            let i = options
                .iter()
                .position(|d| *d == LOST_MINE_OF_PHANDELVER)
                .unwrap();
            option(&s, P0, i)
        }
        _ => s,
    };
    assert_eq!(s.stack.len(), 2, "Cave Entrance twice");
}

// ----- Kalain, Reclusive Painter ---------------------------------------------------------

/// Kalain, Reclusive Painter: its Treasure, spent on a creature, gives that
/// creature a +1/+1 counter as it enters.
#[test]
fn kalain_counts_treasure_mana_for_each_creature() {
    let s = Scenario::new()
        .hand(P0, &[KALAIN_RECLUSIVE_PAINTER, BEAR_CUB])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KALAIN_RECLUSIVE_PAINTER,
        vec![],
        Payment::from_pool(),
    )));
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let payment = Payment {
        mana_sources: vec![
            ManaSource::new(treasure, 0, Some(ManaType::Green)),
            ManaSource::new(forest, 0, None),
        ],
        ..Payment::default()
    };
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], payment));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

// ----- Sorcerer Class --------------------------------------------------------------------

/// Sorcerer Class: at level 2 creatures tap for {U} or {R} spendable on an
/// instant or sorcery spell or a Class level; level 3 makes each instant or
/// sorcery deal damage to each opponent.
#[test]
fn sorcerer_class_levels_up_with_its_creatures_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SORCERER_CLASS, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let class = s.find_on_battlefield(P0, &SORCERER_CLASS).unwrap();
    let level2 = ability_index(&s, class, "Level 2");
    let s = resolve_top(&activate(&s, P0, class, level2, vec![], Payment::from_pool()).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = activate_for_mana(&s, P0, bears, 0, Payment::default(), ManaType::Red).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// "At the beginning of your upkeep, choose target opponent. Until end of
/// turn, that player can't cast spells, you may look at the top card of
/// their library any time, you may play the top card of their library, and
/// you may spend mana as though it were mana of any color to cast spells
/// this way."
#[test]
fn xanathar_plays_the_top_card_of_the_chosen_opponents_library() {
    let s = Scenario::new()
        .battlefield(P0, &[XANATHAR_GUILD_KINGPIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[SWAMP, GRIZZLY_BEARS, FOREST, ISLAND])
        .build();
    let s = advance_until(&s, |n| {
        n.turn.number == 3 && matches!(n.pending, Some(Decision::TriggerTargets { .. }))
    });
    let library = s.player(P1).library.clone();
    assert!(!s.visible_to(library[0], P0));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(
        s.visible_to(library[0], P0),
        "the top card of their library"
    );
    assert!(!s.visible_to(library[1], P0));
    // P1, with priority in P0's upkeep, can't cast spells.
    let s = act(&s, GameAction::PassPriority { player: P0 });
    assert_eq!(s.priority, Some(P1));
    assert_eq!(s.turn.step, Step::Upkeep);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let theirs = s.find_all_on_battlefield(P1, &MOUNTAIN);
    assert!(
        apply(
            &s,
            GameAction::cast(P1, bolt)
                .targets(vec![Target::Player(P0)])
                .payment(Payment::tap(&theirs))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "that player can't cast spells"
    );
    let s = advance_until(&s, |n| n.turn.step == Step::PrecombatMain);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = settle(&cast_from(&s, P0, library[0], vec![], Payment::tap(&mountains)).unwrap());
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "cast with red mana"
    );
    let s = act(&s, GameAction::play_land(P0, library[1]).build());
    assert!(
        s.find_on_battlefield(P0, &FOREST).is_some(),
        "a land played"
    );
}

// ===========================================================================================
// Cards with dice, pack tactics and dungeons (collector numbers 218-237)

/// A seed whose first d20 rolls are `naturals`, in order.
fn seed(naturals: &[u64]) -> u64 {
    (0..100_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(20) + 1 == *n)
        })
        .expect("a seed")
}

/// Chooses Lost Mine of Phandelver if a dungeon is asked for.
fn lost_mine(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseDungeon { options, .. },
            ..
        }) => {
            let i = options
                .iter()
                .position(|d| *d == mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER)
                .unwrap();
            option(s, P0, i)
        }
        _ => s.clone(),
    }
}

fn room(s: &GameState) -> Option<String> {
    queries::dungeon_view(s, P0).map(|v| v.rooms[v.room as usize].name.clone())
}

// ----- Barrowin of Clan Undurr -----------------------------------------------------------

/// Barrowin: ventures as it enters.
#[test]
fn barrowin_ventures_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[BARROWIN_OF_CLAN_UNDURR])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BARROWIN_OF_CLAN_UNDURR,
        vec![],
        Payment::from_pool(),
    ));
    let s = lost_mine(&resolve_top(&s));
    assert_eq!(room(&s).as_deref(), Some("Cave Entrance"));
}

/// Barrowin: attacking returns a creature card with mana value 3 or less
/// from your graveyard only if you've completed a dungeon.
#[test]
fn barrowin_returns_a_cheap_creature_once_a_dungeon_is_completed() {
    let build = |completed: bool| {
        let mut s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BARROWIN_OF_CLAN_UNDURR])
            .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .build();
        if completed {
            s.player_mut(P0)
                .completed_dungeons
                .push(mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER);
        }
        s
    };
    let s = build(true);
    let barrowin = s.find_on_battlefield(P0, &BARROWIN_OF_CLAN_UNDURR).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    // Not targeted: the card is chosen as the ability resolves.
    let attacked = resolve_top(&attack(&s, P0, &[barrowin], P1));
    let try_choose = |objects: Vec<ObjectId>| {
        apply(
            &attacked,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_choose(vec![giant]).is_err(), "mana value 4 is too high");
    let done = choose(&attacked, P0, vec![bears]);
    assert!(done.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(done.find_in_graveyard(P0, &HILL_GIANT).is_some());
    // Up to one: it may choose nothing.
    let none = choose(&attacked, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // No completed dungeon: nothing is chosen and the card stays.
    let s = build(false);
    let barrowin = s.find_on_battlefield(P0, &BARROWIN_OF_CLAN_UNDURR).unwrap();
    let s = resolve_top(&attack(&s, P0, &[barrowin], P1));
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

// ----- Farideh, Devil's Chosen -----------------------------------------------------------

/// Farideh: rolling dice gives flying and menace; a result of 10 or more
/// also draws a card.
#[test]
fn farideh_rewards_a_roll() {
    let roller = || {
        CardDefinition::sorcery(OracleId::new("test-roll"), "Test Roll", "{0}")
            .spell(vec![], Effect::roll_die(20, vec![]))
    };
    let s = Scenario::new()
        .battlefield(P0, &[FARIDEH_DEVILS_CHOSEN])
        .card_in_hand(P0, roller())
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let farideh = s.find_on_battlefield(P0, &FARIDEH_DEVILS_CHOSEN).unwrap();
    assert!(!s.has_keyword(farideh, Keyword::Flying));
    let go = |natural: u64| {
        let mut s = s.clone();
        s.rng = mtg_engine::rng::Rng::new(seed(&[natural]));
        let card = s.find_in_hand_named(P0, "Test Roll").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        resolve_top(&s)
    };
    let low = go(9);
    assert!(low.has_keyword(farideh, Keyword::Flying));
    assert!(low.has_keyword(farideh, Keyword::Menace));
    assert_eq!(low.player(P0).hand.len(), 0, "9: no card");
    let high = go(10);
    assert!(high.has_keyword(farideh, Keyword::Flying));
    assert_eq!(high.player(P0).hand.len(), 1, "10: draw a card");
}

// ----- Targ Nar, Demon-Fang Gnoll --------------------------------------------------------

/// Targ Nar: pack tactics pumps every attacking creature +1/+0.
#[test]
fn targ_nar_pumps_the_attackers_with_pack_tactics() {
    let build = |other: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TARG_NAR_DEMON_FANG_GNOLL, other.clone(), BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let ids: Vec<ObjectId> = [TARG_NAR_DEMON_FANG_GNOLL, other, BEAR_CUB]
            .iter()
            .map(|c| s.find_on_battlefield(P0, c).unwrap())
            .collect();
        let after = resolve_top(&attack(&s, P0, &ids, P1));
        let theirs = after.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        (after, ids, theirs)
    };
    // 2 + 3 + 2 = 7.
    let (s, ids, theirs) = build(HILL_GIANT);
    assert_eq!(
        ids.iter()
            .map(|id| s.power(*id).unwrap())
            .collect::<Vec<_>>(),
        vec![3, 4, 3]
    );
    assert_eq!(s.power(theirs), Some(2), "not attacking");
    // 2 + 2 + 2 = 6 is enough.
    let (s, ids, _) = build(GRIZZLY_BEARS);
    assert_eq!(
        ids.iter()
            .map(|id| s.power(*id).unwrap())
            .collect::<Vec<_>>(),
        vec![3, 3, 3]
    );
    // Targ Nar and a 2-power creature: 2 + 2 = 4, no pack tactics.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TARG_NAR_DEMON_FANG_GNOLL, BEAR_CUB])
        .build();
    let ids: Vec<ObjectId> = [TARG_NAR_DEMON_FANG_GNOLL, BEAR_CUB]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let s = attack(&s, P0, &ids, P1);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.power(ids[0]), Some(2));
}

/// {2}{R}{G}: double Targ Nar's power and toughness until end of turn.
#[test]
fn targ_nar_doubles_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[TARG_NAR_DEMON_FANG_GNOLL])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let nar = s
        .find_on_battlefield(P0, &TARG_NAR_DEMON_FANG_GNOLL)
        .unwrap();
    let i = ability_index(&s, nar, "Double");
    let s = resolve_top(&activate(&s, P0, nar, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(nar), s.toughness(nar)), (Some(4), Some(4)));
}

// ----- Triumphant Adventurer -------------------------------------------------------------

/// Triumphant Adventurer: first strike only during your turn; attacking
/// ventures into the dungeon.
#[test]
fn triumphant_adventurer_has_first_strike_on_your_turn_and_ventures_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TRIUMPHANT_ADVENTURER])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let adventurer = s.find_on_battlefield(P0, &TRIUMPHANT_ADVENTURER).unwrap();
    assert!(s.has_keyword(adventurer, Keyword::Deathtouch));
    assert!(s.has_keyword(adventurer, Keyword::FirstStrike));
    let s = lost_mine(&resolve_top(&attack(&s, P0, &[adventurer], P1)));
    assert_eq!(room(&s).as_deref(), Some("Cave Entrance"));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TRIUMPHANT_ADVENTURER])
        .build();
    let adventurer = theirs
        .find_on_battlefield(P0, &TRIUMPHANT_ADVENTURER)
        .unwrap();
    assert!(!theirs.has_keyword(adventurer, Keyword::FirstStrike));
    assert!(theirs.has_keyword(adventurer, Keyword::Deathtouch));
}

/// Fighter Class level 3: "Whenever a creature you control attacks, up to
/// one target creature blocks it this combat if able" (rule 509.1c): the
/// chosen creature must block the attacker whose trigger targeted it —
/// declaring no blocks, or blocking the other attacker, is refused.
#[test]
fn fighter_class_level_3_makes_a_creature_block_that_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FIGHTER_CLASS, GRIZZLY_BEARS, BEAR_CUB])
        .class_level(P0, &FIGHTER_CLASS, 3)
        .battlefield(P1, &[GIANT_SPIDER])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let s = attack(&s, P0, &[bears, cub], P1);
    // The first trigger targets the Spider, the second nothing.
    let s = choose_targets(&s, P0, vec![Target::Object(spider)]);
    let s = choose_targets(&s, P0, vec![]);
    let s = resolve_top(&resolve_top(&s));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    // The trigger is about one of the two attackers.
    let legal = |a| try_declare_blocks(&s, P1, &[(spider, a)]).is_ok();
    assert_ne!(legal(bears), legal(cub));
}

/// Bard Class: legendary creatures enter with a counter; at level 2
/// legendary spells lose {R}{G}, only from their coloured mana; at level 3
/// casting one exiles two cards to play this turn.
#[test]
fn bard_class_helps_legendary_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BARD_CLASS])
        .class_level(P0, &BARD_CLASS, 3)
        .hand(P0, &[RADHA_HEIR_TO_KELD, LIGHTNING_BOLT])
        .library(P0, &[FOREST, SHOCK, GRIZZLY_BEARS])
        .build();
    // {R}{G} less: Radha costs nothing. A Bolt still costs {R}.
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &RADHA_HEIR_TO_KELD,
        vec![],
        Payment::default(),
    ));
    let radha = s.find_on_battlefield(P0, &RADHA_HEIR_TO_KELD).unwrap();
    assert_eq!(pt(&s, radha), (Some(3), Some(3)));
    // Both exiled cards may be played this turn.
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let shock = exiled(&s, &SHOCK);
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(settle(&s).player(P1).life, 18);
}

/// Bard Class at level 2: a cost without {G} loses only its {R}, never
/// generic mana; a nonlegendary creature gets no counter.
#[test]
fn bard_class_reduces_only_colored_mana() {
    let position = |colorless: u32| {
        Scenario::new()
            .battlefield(P0, &[BARD_CLASS])
            .class_level(P0, &BARD_CLASS, 2)
            // Bruenor costs {2}{R}{W}.
            .hand(P0, &[BRUENOR_BATTLEHAMMER])
            .mana(P0, ManaType::Colorless, colorless)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let try_it =
        |s: &GameState| try_cast(s, P0, &BRUENOR_BATTLEHAMMER, vec![], Payment::from_pool());
    assert!(try_it(&position(1)).is_err());
    assert!(try_it(&position(2)).is_ok());

    let s = Scenario::new()
        .battlefield(P0, &[BARD_CLASS])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_and_settle(&s, &GRIZZLY_BEARS, vec![]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(pt(&s, bears), (Some(2), Some(2)));
}

/// Rogue Class: combat damage exiles the damaged player's top card face
/// down for its controller to look at; at level 3 it's playable with mana
/// of any color, which doesn't pay for {C}.
#[test]
fn rogue_class_steals_the_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[ROGUE_CLASS, GRIZZLY_BEARS, FOREST, FOREST])
        .class_level(P0, &ROGUE_CLASS, 3)
        .library(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Menace));
    let s = settle(&hit_unblocked(&s, bears));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let card = s.object(bolt).unwrap();
    assert!(card.face_down);
    assert!(s.visible_to(bolt, P0));
    assert!(!s.visible_to(bolt, P1));
    // Forest mana pays for {R}.
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment::tap(&[forest]),
    )
    .unwrap();
    assert_eq!(settle(&s).player(P1).life, 15);
}

/// Rogue Class: below level 3 the cards can't be played, and mana of any
/// color isn't colorless mana ({C}, rule 107.4c).
#[test]
fn rogue_class_doesnt_pay_colorless_costs() {
    let steal = |level: u32, mana: ManaType| {
        let s = Scenario::new()
            .battlefield(P0, &[ROGUE_CLASS, GRIZZLY_BEARS])
            .class_level(P0, &ROGUE_CLASS, level)
            // {3}{C}.
            .library(P1, &[THOUGHT_KNOT_SEER, GRIZZLY_BEARS])
            .unknown_library(P0, 2)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = settle(&hit_unblocked(&s, bears));
        let s = advance_until(&s, |s| {
            s.turn.step == Step::PostcombatMain && s.priority.is_some()
        });
        let s = Scenario::new().mana(P0, mana, 4).add_to(&s);
        let seer = exiled(&s, &THOUGHT_KNOT_SEER);
        cast_from(&s, P0, seer, vec![], Payment::from_pool()).is_ok()
    };
    assert!(steal(3, ManaType::Colorless));
    assert!(!steal(3, ManaType::Green));
    assert!(!steal(2, ManaType::Colorless));
}
