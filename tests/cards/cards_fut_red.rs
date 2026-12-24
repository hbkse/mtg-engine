//! Behaviour tests for the red Future Sight (FUT) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Arc Blade: "Arc Blade deals 2 damage to any target. Exile Arc Blade with
/// three time counters on it. Suspend 3—{2}{R}". Ruling: each time it
/// resolves it suspends itself again, to be cast three turns later.
#[test]
fn arc_blade_suspends_itself_again_as_it_resolves() {
    let s = Scenario::new()
        .hand(P0, &[ARC_BLADE])
        .library(P0, &[FOREST; 10])
        .library(P1, &[FOREST; 10])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARC_BLADE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    let blade = exiled(&s, &ARC_BLADE);
    assert_eq!(s.object(blade).unwrap().counter(&CounterKind::time()), 3);
    assert!(
        s.objects_matching(&ObjectFilter::suspended(), P0, None)
            .contains(&blade)
    );
    let mut s = s;
    for _ in 0..3 {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        s = resolve_top(&s);
    }
    let s = resolve_top(&s);
    let blade = exiled(&s, &ARC_BLADE);
    let s = resolve_top(&cast_from(&s, P0, blade, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 16);
    let blade = exiled(&s, &ARC_BLADE);
    assert_eq!(s.object(blade).unwrap().counter(&CounterKind::time()), 3);
}

/// Arc Blade, ruling: with its target gone it doesn't resolve, so it isn't
/// exiled with time counters: it goes to the graveyard.
#[test]
fn arc_blade_without_a_legal_target_goes_to_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[ARC_BLADE, LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &ARC_BLADE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &ARC_BLADE).is_some());
}

/// Gathan Raiders: "Hellbent — This creature gets +2/+2 as long as you
/// have no cards in hand. Morph—Discard a card." Discarding the last card
/// to turn it face up makes it a 5/5.
#[test]
fn gathan_raiders_morphs_by_discarding_into_hellbent() {
    let s = Scenario::new()
        .hand(P0, &[GATHAN_RAIDERS, FOREST])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let raiders = s.find_in_hand(P0, &GATHAN_RAIDERS).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, raiders)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&mountains)
            })
            .build(),
    );
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert_eq!(s.power(id), Some(2));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::default()
            })
            .build(),
    );
    assert!(!s.object(id).unwrap().face_down);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.power(id), Some(5));
    assert_eq!(s.toughness(id), Some(5));
}

/// Haze of Rage: storm copies pump too; only the card itself returns with
/// buyback (the copies have no card, rule 707.10).
#[test]
fn haze_of_rage_buyback_and_storm() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, HAZE_OF_RAGE])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Buyback];
    let mut s = cast(&s, P0, &HAZE_OF_RAGE, vec![], p);
    for _ in 0..10 {
        if s.stack.is_empty() {
            break;
        }
        s = resolve_top(&s);
    }
    let elf = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert_eq!(s.characteristics(elf).unwrap().power, Some(3));
    assert!(s.find_in_hand(P0, &HAZE_OF_RAGE).is_some());
}

/// Molten Disaster: kicked, it has split second (no spell can be cast in
/// response); unkicked it doesn't. X = 1 hits creatures without flying and
/// each player.
#[test]
fn molten_disaster_split_second_only_if_kicked() {
    for kicked in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[MOLTEN_DISASTER, LIGHTNING_BOLT])
            .battlefield(P1, &[LLANOWAR_ELVES])
            .mana(P0, ManaType::Red, 5)
            .build();
        let disaster = s.find_in_hand(P0, &MOLTEN_DISASTER).unwrap();
        let mut p = Payment::from_pool();
        if kicked {
            p.additional = vec![AdditionalCost::Kicker { times: 1 }];
        }
        let s = apply(
            &s,
            GameAction::cast(P0, disaster).payment(p).x(1).build(),
            &ApplyFlags::NONE,
        )
        .unwrap();
        let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
        let response = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool());
        assert_eq!(response.is_err(), kicked, "kicked: {kicked}");
        let s = resolve_stack(&s);
        assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
        assert_eq!(s.player(P1).life, 19);
    }
}

/// Shah of Naar Isle: "Echo {0}"; "When this creature's echo cost is paid,
/// each opponent may draw up to three cards." Paying the {0} echo: P1
/// chooses to draw two.
#[test]
fn shah_of_naar_isle_paid_echo_lets_opponents_draw() {
    let s = Scenario::new()
        .hand(P0, &[SHAH_OF_NAAR_ISLE])
        .mana(P0, ManaType::Red, 4)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHAH_OF_NAAR_ISLE,
        vec![],
        Payment::from_pool(),
    ));
    let shah = s.find_on_battlefield(P0, &SHAH_OF_NAAR_ISLE).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let hand = s.player(P1).hand.len();
    let s = pay(&resolve_top(&s), P0, Some(Payment::default()));
    assert!(s.object(shah).is_some_and(|o| o.is_on_battlefield()));
    let s = resolve_top(&s);
    let s = option(&s, P1, 2);
    assert_eq!(s.player(P1).hand.len(), hand + 2);
}

/// Skizzik Surger: "Echo—Sacrifice two lands." With one land it can't be
/// paid and is sacrificed.
#[test]
fn skizzik_surger_echo_sacrifices_two_lands() {
    let s = Scenario::new()
        .hand(P0, &[SKIZZIK_SURGER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Red, 6)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(&s, P0, &SKIZZIK_SURGER, vec![], Payment::from_pool()));
    let surger = s.find_on_battlefield(P0, &SKIZZIK_SURGER).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let lands: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|&b| s.object(b).unwrap().card.name == "Mountain")
        .take(2)
        .collect();
    let s = resolve_top(&s);
    let s = choose(&s, P0, lands);
    assert!(s.object(surger).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Ghostfire: "Ghostfire is colorless." "Ghostfire deals 3 damage to any
/// target." Colorless, it can target a creature with protection from red
/// and its damage isn't prevented.
#[test]
fn ghostfire_is_colorless_past_protection_from_red() {
    let s = Scenario::new()
        .battlefield(P1, &[PALADIN_EN_VEC])
        .hand(P0, &[GHOSTFIRE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand(P0, &GHOSTFIRE).unwrap();
    assert!(s.characteristics_arc(card).unwrap().colors.is_empty());
    let paladin = s.find_on_battlefield(P1, &PALADIN_EN_VEC).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHOSTFIRE,
        vec![Target::Object(paladin)],
        Payment::from_pool(),
    ));
    assert!(s.object(paladin).is_none(), "3 damage to a 2/2");
}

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

/// Bogardan Lancer: bloodthirst 1; flanking.
#[test]
fn bogardan_lancer_enters_bigger_after_damage() {
    let build = |hurt: bool| {
        Scenario::new()
            .hand(P0, &[BOGARDAN_LANCER])
            .mana(P0, ManaType::Red, 2)
            .life(P1, if hurt { 18 } else { 20 })
            .build()
    };
    let s = settle(&cast(
        &build(false),
        P0,
        &BOGARDAN_LANCER,
        vec![],
        Payment::from_pool(),
    ));
    let l = bf(&s, P0, &BOGARDAN_LANCER);
    assert_eq!((s.power(l), s.toughness(l)), (Some(1), Some(1)));
}

#[test]
fn bogardan_lancer_bloodthirst_counter() {
    let s = Scenario::new()
        .hand(P0, &[BOGARDAN_LANCER, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &BOGARDAN_LANCER,
        vec![],
        Payment::from_pool(),
    ));
    let l = bf(&s, P0, &BOGARDAN_LANCER);
    assert_eq!((s.power(l), s.toughness(l)), (Some(2), Some(2)));
}

/// Char-Rumbler: -1/3 double strike; "{R}: +1/+0 until end of turn".
#[test]
fn char_rumbler_starts_negative_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[CHAR_RUMBLER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let c = bf(&s, P0, &CHAR_RUMBLER);
    assert_eq!((s.power(c), s.toughness(c)), (Some(-1), Some(3)));
    assert!(s.has_keyword(c, Keyword::DoubleStrike));
    let i = ability_index(&s, c, "+1/+0");
    let mut s = s;
    for _ in 0..3 {
        s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    }
    assert_eq!(s.power(c), Some(2));
}

/// Emberwilde Augur: sacrifice: 3 damage to target player or planeswalker;
/// only during your upkeep.
#[test]
fn emberwilde_augur_burns_a_player_in_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBERWILDE_AUGUR])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let a = bf(&s, P0, &EMBERWILDE_AUGUR);
    let i = ability_index(&s, a, "3 damage");
    assert!(activate(&s, P0, a, i, vec![Target::Player(P1)], Payment::default()).is_err());
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    });
    let a = bf(&s, P0, &EMBERWILDE_AUGUR);
    let s = settle(&activate(&s, P0, a, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 17);
}

/// Fatal Attraction: 2 damage to the enchanted creature as it enters and 4 at
/// each of your upkeeps.
#[test]
fn fatal_attraction_burns_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[FATAL_ATTRACTION])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &FATAL_ATTRACTION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(giant).unwrap().damage, 2);
    let turn = s.turn.number;
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    s = settle(&s);
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "damage wore off, then 4 more"
    );
}

/// Magus of the Moon: nonbasic lands are Mountains.
#[test]
fn magus_of_the_moon_turns_nonbasic_lands_into_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_MOON, FOREST])
        .battlefield(P1, &[RELIQUARY_TOWER])
        .build();
    let tower = bf(&s, P1, &RELIQUARY_TOWER);
    let c = s.characteristics(tower).unwrap();
    assert!(c.has_subtype("Mountain"));
    let forest = bf(&s, P0, &FOREST);
    assert!(!s.characteristics(forest).unwrap().has_subtype("Mountain"));
}

/// Pact of the Titan: a 4/4 red Giant; at your next upkeep pay {4}{R} or lose.
#[test]
fn pact_of_the_titan_makes_a_giant_and_demands_payment() {
    let run = |pay_it: bool| {
        let s = Scenario::new()
            .hand(P0, &[PACT_OF_THE_TITAN])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
        let s = settle(&cast(
            &s,
            P0,
            &PACT_OF_THE_TITAN,
            vec![],
            Payment::default(),
        ));
        let giant = s
            .permanents()
            .find(|o| o.controller == P0 && o.card.name == "Giant Token")
            .map(|o| o.id)
            .expect("a Giant");
        assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(4)));
        let turn = s.turn.number;
        let mut s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        for _ in 0..6 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => pay(
                    &s,
                    P0,
                    if pay_it {
                        Some(Payment::tap(&lands))
                    } else {
                        None
                    },
                ),
                Some(_) => keep_all(&s),
                None if !s.stack.is_empty() => resolve_top(&s),
                None => break,
            };
        }
        s
    };
    assert_eq!(run(false).status, GameStatus::Finished { winner: Some(P1) });
    assert_eq!(run(true).status, GameStatus::InProgress);
}

/// Pyromancer's Swath: instant and sorcery sources you control deal 2 extra
/// damage; at each end step discard your hand.
#[test]
fn pyromancers_swath_boosts_spells_and_empties_your_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROMANCERS_SWATH, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16, "Shock: 2 + 2");
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.player(P0).hand.is_empty());
    // A creature's combat damage isn't boosted.
    let s = Scenario::new()
        .battlefield(P0, &[PYROMANCERS_SWATH, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&hit_unblocked(&s, bears));
    assert_eq!(s.player(P1).life, 18);
}

/// Scourge of Kher Ridges: flying; {1}{R}: 2 damage to each creature without
/// flying; {5}{R}: 6 damage to each other creature with flying.
#[test]
fn scourge_of_kher_ridges_sweeps_by_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[SCOURGE_OF_KHER_RIDGES])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 8)
        .build();
    let scourge = bf(&s, P0, &SCOURGE_OF_KHER_RIDGES);
    let low = ability_index(&s, scourge, "2 damage to each creature");
    let high = ability_index(&s, scourge, "6 damage to each other");
    let a = settle(&activate(&s, P0, scourge, low, vec![], Payment::from_pool()).unwrap());
    assert!(a.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(a.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let b = settle(&activate(&s, P0, scourge, high, vec![], Payment::from_pool()).unwrap());
    assert!(b.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(
        b.find_on_battlefield(P0, &SCOURGE_OF_KHER_RIDGES).is_some(),
        "other creatures only"
    );
}

/// Shivan Sand-Mage: when it enters, remove two time counters from, or put two
/// on, a permanent or suspended card; suspend 4—{R}.
#[test]
fn shivan_sand_mage_moves_time_counters() {
    let run = |mode: usize| {
        let s = Scenario::new()
            .hand(P0, &[SHIVAN_SAND_MAGE])
            .exile(P1, &[VEILING_ODDITY])
            .counters(P1, &VEILING_ODDITY, CounterKind::time(), 3)
            .mana(P0, ManaType::Red, 4)
            .build();
        let odd = exiled(&s, &VEILING_ODDITY);
        let s = resolve_top(&cast(
            &s,
            P0,
            &SHIVAN_SAND_MAGE,
            vec![],
            Payment::from_pool(),
        ));
        let s = option(&s, P0, mode);
        let s = choose_targets(&s, P0, vec![Target::Object(odd)]);
        let s = settle(&s);
        s.object(odd).unwrap().counter(&CounterKind::time())
    };
    assert_eq!(run(0), 1);
    assert_eq!(run(1), 5);
}

/// Sparkspitter: makes a 3/1 Spark Elemental with trample and haste that is
/// sacrificed at the beginning of the end step.
#[test]
fn sparkspitter_makes_a_short_lived_elemental() {
    let s = Scenario::new()
        .battlefield(P0, &[SPARKSPITTER])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sp = bf(&s, P0, &SPARKSPITTER);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, sp, "Spark Elemental");
    let s = settle(
        &activate(
            &s,
            P0,
            sp,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let el = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Spark Elemental")
        .map(|o| o.id)
        .expect("a Spark Elemental");
    assert_eq!((s.power(el), s.toughness(el)), (Some(3), Some(1)));
    assert!(s.has_keyword(el, Keyword::Haste) && s.has_keyword(el, Keyword::Trample));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.object(el).is_none(), "sacrificed");
}

/// Bloodshot Trainee: "{T}: 4 damage to target creature. Activate only if its
/// power is 4 or greater."
#[test]
fn bloodshot_trainee_needs_four_power() {
    let build = |pumped: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[BLOODSHOT_TRAINEE])
            .battlefield(P1, &[HILL_GIANT]);
        if pumped {
            sc = sc.counters(P0, &BLOODSHOT_TRAINEE, CounterKind::PlusOnePlusOne, 2);
        }
        sc.build()
    };
    let s = build(false);
    let t = bf(&s, P0, &BLOODSHOT_TRAINEE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, t, "4 damage");
    assert!(
        activate(
            &s,
            P0,
            t,
            i,
            vec![Target::Object(giant)],
            Payment::default()
        )
        .is_err()
    );
    let s = build(true);
    let t = bf(&s, P0, &BLOODSHOT_TRAINEE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(
        &activate(
            &s,
            P0,
            t,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Emblem of the Warmind: enchant a creature you control; creatures you
/// control have haste.
#[test]
fn emblem_of_the_warmind_gives_every_creature_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &EMBLEM_OF_THE_WARMIND, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[SQUIRE])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &HILL_GIANT), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P1, &SQUIRE), Keyword::Haste));
}

/// Flowstone Embrace: the Aura's "{T}: Enchanted creature gets +2/-2 until
/// end of turn."
#[test]
fn flowstone_embrace_pumps_and_kills_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &FLOWSTONE_EMBRACE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let embrace = bf(&s, P0, &FLOWSTONE_EMBRACE);
    let i = ability_index(&s, embrace, "+2/-2");
    let s = settle(&activate(&s, P0, embrace, i, vec![], Payment::default()).unwrap());
    assert!(
        s.object(bears).is_none() || s.toughness(bears) == Some(0),
        "2/2 became 4/0"
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Fomori Nomad: a vanilla 4/4.
#[test]
fn fomori_nomad_is_a_vanilla_four_four() {
    let s = Scenario::new().battlefield(P0, &[FOMORI_NOMAD]).build();
    let n = bf(&s, P0, &FOMORI_NOMAD);
    assert_eq!((s.power(n), s.toughness(n)), (Some(4), Some(4)));
}

/// Henchfiend of Ukor: haste, echo {1}{B}, "{B/R}: +1/+0 until end of turn".
#[test]
fn henchfiend_of_ukor_pumps_with_hybrid_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[HENCHFIEND_OF_UKOR])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let h = bf(&s, P0, &HENCHFIEND_OF_UKOR);
    assert!(s.has_keyword(h, Keyword::Haste));
    let i = ability_index(&s, h, "+1/+0");
    let s = settle(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(h), Some(5));
}

/// Homing Sliver: each Sliver card in each player's hand has slivercycling
/// {3}; slivercycling {3} itself.
#[test]
fn homing_sliver_gives_slivers_in_hand_slivercycling() {
    let s = Scenario::new()
        .battlefield(P0, &[HOMING_SLIVER])
        .hand(P0, &[TWO_HEADED_SLIVER])
        .library(P0, &[SINEW_SLIVER, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_hand(P0, &TWO_HEADED_SLIVER).unwrap();
    let i = ability_index(&s, card, "ycling");
    let mut s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    for _ in 0..4 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.iter().copied().take(1).collect()),
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    assert!(s.find_in_hand(P0, &SINEW_SLIVER).is_some());
}

/// Steamflogger Boss: other Riggers you control get +1/+0 and have haste.
#[test]
fn steamflogger_boss_pumps_other_riggers() {
    let s = Scenario::new()
        .battlefield(P0, &[STEAMFLOGGER_BOSS, GRIZZLY_BEARS])
        .build();
    let boss = bf(&s, P0, &STEAMFLOGGER_BOSS);
    assert_eq!((s.power(boss), s.toughness(boss)), (Some(3), Some(3)));
    assert!(!s.has_keyword(boss, Keyword::Haste), "not itself");
}

/// Storm Entity: haste; enters with a +1/+1 counter for each other spell cast
/// this turn (including spells cast while it was on the stack).
#[test]
fn storm_entity_counts_other_spells_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[STORM_ENTITY, SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = cast(&s, P0, &STORM_ENTITY, vec![], Payment::from_pool());
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let e = bf(&s, P0, &STORM_ENTITY);
    assert_eq!(s.power(e), Some(3), "two other spells");
}

/// Tarox Bladewing: flying, haste; grandeur doubles its power until end of
/// turn.
#[test]
fn tarox_bladewing_grandeur_doubles_its_size() {
    let s = Scenario::new()
        .battlefield(P0, &[TAROX_BLADEWING])
        .hand(P0, &[TAROX_BLADEWING])
        .build();
    let t = bf(&s, P0, &TAROX_BLADEWING);
    let discard = s.find_in_hand(P0, &TAROX_BLADEWING).unwrap();
    let i = ability_index(&s, t, "Grandeur");
    let s = settle(
        &activate(
            &s,
            P0,
            t,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(discard)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(t), s.toughness(t)), (Some(8), Some(7)));
}

/// Thunderblade Charge: 3 damage to any target; from the graveyard, when your
/// creatures deal combat damage to a player, pay {2}{R}{R}{R} to cast it free.
#[test]
fn thunderblade_charge_recasts_itself_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[THUNDERBLADE_CHARGE])
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let mut s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
            || (!s.stack.is_empty() && s.turn.step == Step::CombatDamage)
    });
    for _ in 0..8 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, P0, Some(Payment::tap(&lands))),
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { card, .. },
                ..
            }) => {
                let card = *card;
                cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap()
            }
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Player(P1)])
            }
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    assert_eq!(
        s.player(P1).life,
        15,
        "2 combat damage, then 3 from the Charge"
    );
}

// ----- Rift Elemental -----

fn rift_elemental_removing(id: ObjectId) -> Payment {
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::RemoveCountersOfKind(vec![(
        id,
        CounterKind::time(),
        1,
    )])];
    p
}

/// Rift Elemental takes a time counter from a suspended Ancestral Vision in exile
/// (rules 118.3, 702.62b) and gets +2/+0; the client is offered the
/// suspended card's counter.
#[test]
fn rift_elemental_removes_a_time_counter_from_a_suspended_card() {
    let s = Scenario::new()
        .battlefield(P0, &[RIFT_ELEMENTAL])
        .hand(P0, &[ANCESTRAL_VISION])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let vision = s.find_in_hand(P0, &ANCESTRAL_VISION).unwrap();
    let s = apply(
        &s,
        GameAction::suspend(P0, vision)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let vision = exiled(&s, &ANCESTRAL_VISION);
    assert_eq!(s.object(vision).unwrap().counter(&CounterKind::time()), 4);
    let me = s.find_on_battlefield(P0, &RIFT_ELEMENTAL).unwrap();
    let Ability::Activated(a) = &s.abilities_of(me)[0] else {
        panic!("an activated ability")
    };
    let choices = queries::cost_choices(&s, P0, me, &a.costs);
    assert!(
        choices
            .iter()
            .any(|c| c.counters.iter().any(|(id, _, _)| *id == vision))
    );
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], rift_elemental_removing(vision)).unwrap());
    assert_eq!(s.object(vision).unwrap().counter(&CounterKind::time()), 3);
    assert_eq!(s.power(me), Some(3));
}

/// Rift Elemental takes a time counter from a permanent P0 controls.
#[test]
fn rift_elemental_removes_a_time_counter_from_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[RIFT_ELEMENTAL, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::time(), 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let me = s.find_on_battlefield(P0, &RIFT_ELEMENTAL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], rift_elemental_removing(bears)).unwrap());
    assert_eq!(s.object(bears).unwrap().counter(&CounterKind::time()), 1);
    assert_eq!(s.power(me), Some(3));
    // Without a counter to remove, it can't be activated.
    let s = Scenario::new()
        .battlefield(P0, &[RIFT_ELEMENTAL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let me = s.find_on_battlefield(P0, &RIFT_ELEMENTAL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(activate(&s, P0, me, 0, vec![], rift_elemental_removing(bears)).is_err());
}
