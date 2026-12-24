//! Behaviour tests for the green Planar Chaos (PLC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Giant Dustwasp: "Flying. Suspend 4—{1}{G}". Cast through suspend it has
/// haste (rule 702.62a): it attacks the turn it comes in.
#[test]
fn giant_dustwasp_comes_in_with_haste_after_four_upkeeps() {
    let s = Scenario::new()
        .hand(P0, &[GIANT_DUSTWASP])
        .library(P0, &[FOREST; 12])
        .library(P1, &[FOREST; 12])
        .mana(P0, ManaType::Green, 2)
        .build();
    let wasp = s.find_in_hand(P0, &GIANT_DUSTWASP).unwrap();
    let mut s = act(
        &s,
        GameAction::suspend(P0, wasp)
            .payment(Payment::from_pool())
            .build(),
    );
    for _ in 0..4 {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        s = resolve_top(&s);
    }
    let s = resolve_top(&s);
    let card = exiled(&s, &GIANT_DUSTWASP);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    let wasp = s.find_on_battlefield(P0, &GIANT_DUSTWASP).unwrap();
    assert!(s.has_keyword(wasp, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[wasp], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 17);
}

/// Timbermare: "Haste"; "Echo {5}{G}"; "When this creature enters, tap
/// all other creatures."
#[test]
fn timbermare_taps_all_other_creatures() {
    let s = Scenario::new()
        .hand(P0, &[TIMBERMARE])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TIMBERMARE,
        vec![],
        Payment::from_pool(),
    )));
    let mare = s.find_on_battlefield(P0, &TIMBERMARE).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(elves).unwrap().tapped && s.object(bears).unwrap().tapped);
    assert!(!s.object(mare).unwrap().tapped);
    // Echo {5}{G} unpaid at the next upkeep: sacrificed.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.object(mare).is_none());
}

/// Wild Pair: "Whenever a creature enters, if you cast it from your hand,
/// you may search your library for a creature card with the same total
/// power and toughness, put it onto the battlefield, then shuffle." Grizzly
/// Bears (total 4) can find another Grizzly Bears, never Hill Giant
/// (total 6).
#[test]
fn wild_pair_finds_a_creature_with_the_same_total() {
    let s = Scenario::new()
        .battlefield(P0, &[WILD_PAIR])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_prompt_readable("Wild Pair", &s);
    let s = option(&s, P0, 1);
    assert_prompt_readable("Wild Pair search", &s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1, "only the Bears");
    let s = choose(&s, P0, candidates);
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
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

/// Ana Battlemage: kicker {2}{U} and/or {1}{B}; kicked with {2}{U}, target
/// player discards three cards.
#[test]
fn ana_battlemage_discard_kicker() {
    let s = Scenario::new()
        .hand(P0, &[ANA_BATTLEMAGE])
        .hand(P1, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &ANA_BATTLEMAGE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::KickerAt(0)],
                ..Payment::from_pool()
            })
            .build(),
    );
    let mut s = resolve_top(&s);
    for _ in 0..6 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Player(P1)])
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { .. },
                ..
            }) => {
                let picks: Vec<_> = s.player(P1).hand.iter().copied().take(3).collect();
                choose(&s, *player, picks)
            }
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Ana Battlemage: unkicked, neither ability triggers.
#[test]
fn ana_battlemage_unkicked_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[ANA_BATTLEMAGE])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast(&s, P0, &ANA_BATTLEMAGE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).hand.len(), 3);
    assert!(s.find_on_battlefield(P0, &ANA_BATTLEMAGE).is_some());
}

/// Ana Battlemage: kicked with {1}{B}, tap target untapped creature and that
/// creature deals damage equal to its power to its controller.
#[test]
fn ana_battlemage_tap_kicker_hurts_the_creatures_controller() {
    let s = Scenario::new()
        .hand(P0, &[ANA_BATTLEMAGE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let card = s.find_in_hand(P0, &ANA_BATTLEMAGE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::KickerAt(1)],
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(s.player(P1).life, 17);
}

/// Citanul Woodreaders: kicker {2}{G}; when it enters, if it was kicked, draw
/// two cards.
#[test]
fn citanul_woodreaders_draws_only_when_kicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[CITANUL_WOODREADERS])
            .mana(P0, ManaType::Green, 6)
            .unknown_library(P0, 10)
            .build()
    };
    let s = settle(&cast(
        &build(),
        P0,
        &CITANUL_WOODREADERS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 0);
    let s = build();
    let card = s.find_in_hand(P0, &CITANUL_WOODREADERS).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Kicker { times: 1 }],
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Deadwood Treefolk: vanishing 3; when it enters or leaves the battlefield,
/// return another target creature card from your graveyard to your hand.
#[test]
fn deadwood_treefolk_returns_creatures_going_and_coming() {
    let s = Scenario::new()
        .hand(P0, &[DEADWOOD_TREEFOLK])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 6)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEADWOOD_TREEFOLK,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let mut s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    for _ in 0..3 {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        for _ in 0..8 {
            s = match &s.pending {
                Some(Decision::TriggerTargets { .. }) => {
                    choose_targets(&s, P0, vec![Target::Object(giant)])
                }
                Some(_) => keep_all(&s),
                None if !s.stack.is_empty() => resolve_top(&s),
                None => break,
            };
        }
    }
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some(), "when it left");
    assert!(s.find_in_graveyard(P0, &DEADWOOD_TREEFOLK).is_some());
}

/// Evolution Charm: a basic land to hand; a creature card from your graveyard
/// to hand; target creature gains flying.
#[test]
fn evolution_charm_has_three_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[EVOLUTION_CHARM])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .battlefield(P0, &[HILL_GIANT])
            .library(P0, &[FOREST, SWAMP])
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = bf(&s, P0, &HILL_GIANT);
    let mut a = cast_mode(
        &s,
        P0,
        &EVOLUTION_CHARM,
        vec![],
        Payment::from_pool(),
        Some(0),
    );
    a = resolve_top(&a);
    for _ in 0..3 {
        a = match &a.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&a, P0, candidates.iter().copied().take(1).collect()),
            Some(_) => keep_all(&a),
            None => break,
        };
    }
    assert_eq!(a.player(P0).hand.len(), 1, "a basic land");
    let b = settle(&cast_mode(
        &s,
        P0,
        &EVOLUTION_CHARM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(b.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let c = settle(&cast_mode(
        &s,
        P0,
        &EVOLUTION_CHARM,
        vec![Target::Object(giant)],
        Payment::from_pool(),
        Some(2),
    ));
    assert!(c.has_keyword(giant, Keyword::Flying));
}

/// Fungal Behemoth: power and toughness equal the +1/+1 counters on creatures
/// you control (its own included); suspend X; whenever a time counter is
/// removed from it while exiled, you may put a +1/+1 counter on target
/// creature.
#[test]
fn fungal_behemoth_counts_counters_on_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FUNGAL_BEHEMOTH, GRIZZLY_BEARS])
        .counters(P0, &FUNGAL_BEHEMOTH, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .build();
    let f = bf(&s, P0, &FUNGAL_BEHEMOTH);
    assert_eq!(
        (s.power(f), s.toughness(f)),
        (Some(7), Some(7)),
        "2 own + 3 + 2 base"
    );
}

#[test]
fn fungal_behemoth_grows_a_creature_as_time_counters_leave() {
    let s = Scenario::new()
        .exile(P0, &[FUNGAL_BEHEMOTH])
        .counters(P0, &FUNGAL_BEHEMOTH, CounterKind::time(), 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let turn = s.turn.number;
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    for _ in 0..8 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Object(bears)])
            }
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { .. },
                ..
            }) => option(&s, P0, 0),
            Some(Decision::EffectChoice { .. }) => option(&s, P0, 1),
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Hunting Wilds: search for up to two Forests tapped; kicked, untap them and
/// they become 3/3 green creatures with haste that are still lands.
#[test]
fn hunting_wilds_kicked_animates_the_forests() {
    let build = || {
        Scenario::new()
            .hand(P0, &[HUNTING_WILDS])
            .library(P0, &[FOREST, FOREST, SWAMP])
            .mana(P0, ManaType::Green, 8)
            .build()
    };
    let run = |kick: bool| {
        let s = build();
        let card = s.find_in_hand(P0, &HUNTING_WILDS).unwrap();
        let s = act(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment {
                    additional: if kick {
                        vec![AdditionalCost::Kicker { times: 1 }]
                    } else {
                        vec![]
                    },
                    ..Payment::from_pool()
                })
                .build(),
        );
        let mut s = resolve_top(&s);
        for _ in 0..4 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::ChooseCards { candidates, .. },
                    ..
                }) => choose(&s, P0, candidates.clone()),
                Some(_) => keep_all(&s),
                None => break,
            };
        }
        settle(&s)
    };
    let s = run(false);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(forests.len(), 2);
    assert!(forests.iter().all(|f| s.object(*f).unwrap().tapped));
    assert!(forests.iter().all(|f| s.power(*f).is_none()));
    let s = run(true);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(forests.len(), 2);
    for f in forests {
        assert!(!s.object(f).unwrap().tapped, "untapped");
        assert_eq!((s.power(f), s.toughness(f)), (Some(3), Some(3)));
        assert!(s.has_keyword(f, Keyword::Haste));
    }
}

/// Jedit Ojanen of Efrava: forestwalk; whenever it attacks or blocks, create a
/// 2/2 green Cat Warrior token with forestwalk.
#[test]
fn jedit_ojanen_makes_a_cat_warrior_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[JEDIT_OJANEN_OF_EFRAVA])
        .build();
    let jedit = bf(&s, P0, &JEDIT_OJANEN_OF_EFRAVA);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[jedit], P1);
    let s = settle(&s);
    let cat = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Cat Warrior Token")
        .map(|o| o.id)
        .expect("a Cat Warrior");
    assert_eq!((s.power(cat), s.toughness(cat)), (Some(2), Some(2)));
    assert!(s.has_keyword(cat, Keyword::Forestwalk));
}

#[test]
fn jedit_ojanen_makes_a_cat_warrior_when_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[JEDIT_OJANEN_OF_EFRAVA])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let jedit = bf(&s, P0, &JEDIT_OJANEN_OF_EFRAVA);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[bears], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, jedit, bears);
    let s = settle(&s);
    assert!(
        s.permanents()
            .any(|o| o.controller == P0 && o.card.name == "Cat Warrior Token")
    );
}

/// Kavu Predator: trample; whenever an opponent gains life, put that many
/// +1/+1 counters on it (not when you gain life).
#[test]
fn kavu_predator_grows_when_an_opponent_gains_life() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[KAVU_PREDATOR])
            .hand(P0, &[MIDNIGHT_CHARM])
            .hand(P1, &[MIDNIGHT_CHARM])
            .mana(P0, ManaType::Black, 1)
            .mana(P1, ManaType::Black, 1)
            .build()
    };
    let s = build();
    let k = bf(&s, P0, &KAVU_PREDATOR);
    assert!(s.has_keyword(k, Keyword::Trample));
    let mine = settle(&cast_mode(
        &s,
        P0,
        &MIDNIGHT_CHARM,
        vec![Target::Object(k)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(
        mine.object(k)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0,
        "you gaining life doesn't count"
    );
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KAVU_PREDATOR])
        .hand(P1, &[MIDNIGHT_CHARM])
        .mana(P1, ManaType::Black, 1)
        .build();
    let k = bf(&theirs, P0, &KAVU_PREDATOR);
    let theirs = settle(&cast_mode(
        &theirs,
        P1,
        &MIDNIGHT_CHARM,
        vec![Target::Object(k)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(
        theirs
            .object(k)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Life and Limb: all Forests and Saprolings are 1/1 green Saproling
/// creatures and Forest lands in addition to their other types.
#[test]
fn life_and_limb_animates_forests_and_saprolings() {
    let s = Scenario::new()
        .battlefield(P0, &[LIFE_AND_LIMB, FOREST])
        .battlefield(P1, &[FOREST, SWAMP])
        .build();
    let mine = bf(&s, P0, &FOREST);
    let theirs = bf(&s, P1, &FOREST);
    let swamp = bf(&s, P1, &SWAMP);
    for f in [mine, theirs] {
        assert_eq!((s.power(f), s.toughness(f)), (Some(1), Some(1)));
        let c = s.characteristics(f).unwrap();
        assert!(c.has_subtype("Saproling") && c.has_subtype("Forest"));
        assert!(c.colors.contains(&Color::Green));
    }
    assert!(s.power(swamp).is_none());
}

/// Magus of the Library: "{T}: Draw a card. Activate only if you have exactly
/// seven cards in hand."
#[test]
fn magus_of_the_library_needs_exactly_seven_cards() {
    let build = |n: usize| {
        let mut s = Scenario::new()
            .battlefield(P0, &[MAGUS_OF_THE_LIBRARY])
            .unknown_library(P0, 20);
        s = s.unknown_hand(P0, n);
        s.build()
    };
    let draw = |n: usize| {
        let s = build(n);
        let m = bf(&s, P0, &MAGUS_OF_THE_LIBRARY);
        let i = ability_index(&s, m, "Draw a card");
        activate(&s, P0, m, i, vec![], Payment::default())
    };
    assert!(draw(6).is_err());
    assert!(draw(8).is_err());
    let s = settle(&draw(7).unwrap());
    assert_eq!(s.player(P0).hand.len(), 8);
}

/// Mire Boa: swampwalk; "{G}: Regenerate this creature."
#[test]
fn mire_boa_regenerates_and_walks_swamps() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MIRE_BOA])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let boa = bf(&s, P0, &MIRE_BOA);
    assert!(s.has_keyword(boa, Keyword::Swampwalk));
    let i = ability_index(&s, boa, "Regenerate this creature");
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(boa)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&activate(&s, P0, boa, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &MIRE_BOA).is_some());
}

/// Pouncing Wurm: kicked, it enters with three +1/+1 counters and has haste
/// (permanently); unkicked it's a plain 3/3.
#[test]
fn pouncing_wurm_kicked_is_a_hasty_6_6() {
    let build = || {
        Scenario::new()
            .hand(P0, &[POUNCING_WURM])
            .mana(P0, ManaType::Green, 7)
            .build()
    };
    let s = settle(&cast(
        &build(),
        P0,
        &POUNCING_WURM,
        vec![],
        Payment::from_pool(),
    ));
    let w = bf(&s, P0, &POUNCING_WURM);
    assert_eq!((s.power(w), s.toughness(w)), (Some(3), Some(3)));
    assert!(!s.has_keyword(w, Keyword::Haste));
    let s = build();
    let card = s.find_in_hand(P0, &POUNCING_WURM).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Kicker { times: 1 }],
                ..Payment::from_pool()
            })
            .build(),
    ));
    let w = bf(&s, P0, &POUNCING_WURM);
    assert_eq!((s.power(w), s.toughness(w)), (Some(6), Some(6)));
    assert!(s.has_keyword(w, Keyword::Haste));
}

/// Pouncing Wurm: kicked, it entered with haste (614.1c), which it keeps as
/// a copy of something else; what becomes a copy of it has no haste, nor
/// does one that enters while creatures have no abilities (614.12).
#[test]
fn costs_pouncing_wurm_keeps_the_haste_it_entered_with() {
    let become_copy = CardDefinition::instant(OracleId::new("test-mirror"), "Mirror", "{0}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().separate_word(),
        ],
        Effect::BecomeCopy {
            what: Objects::Target(0),
            of: Objects::Target(1),
            except: Default::default(),
            keep_this_ability: false,
            until_end_of_turn: true,
        },
    );
    let no_abilities = CardDefinition::enchantment(OracleId::new("test-humble"), "Humble", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            },
        }));
    let enter = |humble: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[POUNCING_WURM])
            .card_in_hand(P0, become_copy.clone())
            .mana(P0, ManaType::Green, 7);
        if humble {
            sc = sc.permanent(P0, no_abilities.clone());
        }
        let s = sc.build();
        resolve_stack(&cast(&s, P0, &POUNCING_WURM, vec![], kicked(&[])))
    };
    let s = enter(false);
    let wurm = bf(&s, P0, &POUNCING_WURM);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mirror = |what: ObjectId, of: ObjectId| {
        let card = s.find_in_hand_named(P0, "Mirror").unwrap();
        let targets = vec![Target::Object(what), Target::Object(of)];
        resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap())
    };
    let a = mirror(wurm, bears);
    assert_eq!(
        (a.power(wurm), a.has_keyword(wurm, Keyword::Haste)),
        (Some(5), true)
    );
    let b = mirror(bears, wurm);
    assert_eq!(
        (b.power(bears), b.has_keyword(bears, Keyword::Haste)),
        (Some(3), false)
    );
    let s = enter(true);
    let wurm = bf(&s, P0, &POUNCING_WURM);
    assert_eq!(
        (s.power(wurm), s.has_keyword(wurm, Keyword::Haste)),
        (Some(3), false)
    );
}

/// Psychotrope Thallid and Vitaspore Thallid: spore counters, Saprolings, and
/// their Saproling-sacrifice abilities.
#[test]
fn thallids_make_and_use_saprolings() {
    let spore = CounterKind::Named("spore".into());
    let s = Scenario::new()
        .battlefield(P0, &[PSYCHOTROPE_THALLID, VITASPORE_THALLID, GRIZZLY_BEARS])
        .counters(P0, &PSYCHOTROPE_THALLID, spore.clone(), 3)
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 10)
        .build();
    let psy = bf(&s, P0, &PSYCHOTROPE_THALLID);
    let vita = bf(&s, P0, &VITASPORE_THALLID);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let make = ability_index(&s, psy, "Create a 1/1 green Saproling");
    let s = resolve_top(&activate(&s, P0, psy, make, vec![], Payment::default()).unwrap());
    let sap = s
        .permanents()
        .find(|o| o.card.name == "Saproling Token")
        .map(|o| o.id)
        .unwrap();
    let draw = ability_index(&s, psy, "Draw a card");
    let hand = s.player(P0).hand.len();
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            psy,
            draw,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sap)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s2.player(P0).hand.len(), hand + 1);
    let haste = ability_index(&s, vita, "gains haste");
    let s3 = resolve_top(
        &activate(
            &s,
            P0,
            vita,
            haste,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sap)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s3.has_keyword(bears, Keyword::Haste));
}

/// Reflex Sliver: all Sliver creatures have haste.
#[test]
fn reflex_sliver_gives_every_sliver_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[REFLEX_SLIVER])
        .battlefield(P1, &[TWO_HEADED_SLIVER, GRIZZLY_BEARS])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &REFLEX_SLIVER), Keyword::Haste));
    assert!(s.has_keyword(bf(&s, P1, &TWO_HEADED_SLIVER), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P1, &GRIZZLY_BEARS), Keyword::Haste));
}

/// Sophic Centaur: "{2}{G}{G}, {T}, Discard a card: You gain 2 life for each
/// card in your hand."
#[test]
fn sophic_centaur_gains_two_per_card_left_in_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[SOPHIC_CENTAUR])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let c = bf(&s, P0, &SOPHIC_CENTAUR);
    let discard = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, c, "2 life for each card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(discard)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 24, "two cards left");
}

/// Uktabi Drake: flying, haste, echo {1}{G}{G}.
#[test]
fn uktabi_drake_has_echo() {
    let s = Scenario::new()
        .hand(P0, &[UKTABI_DRAKE])
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let s = settle(&cast(&s, P0, &UKTABI_DRAKE, vec![], Payment::from_pool()));
    let d = bf(&s, P0, &UKTABI_DRAKE);
    assert!(s.has_keyword(d, Keyword::Flying) && s.has_keyword(d, Keyword::Haste));
    let turn = s.turn.number;
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    for _ in 0..6 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, P0, None),
            Some(_) => keep_all(&s),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    assert!(
        s.find_in_graveyard(P0, &UKTABI_DRAKE).is_some(),
        "echo unpaid"
    );
}

/// Utopia Vow: enchanted creature can't attack or block and has "{T}: Add one
/// mana of any color."
#[test]
fn utopia_vow_turns_a_creature_into_a_mana_source() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &UTOPIA_VOW, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = (0..s.characteristics(bears).unwrap().abilities.len())
        .find(|i| {
            matches!(
                s.characteristics(bears).unwrap().abilities[*i],
                Ability::Activated(ActivatedAbility {
                    mana_ability: true,
                    ..
                })
            )
        })
        .expect("a granted mana ability");
    let s2 = activate_for_mana(&s, P0, bears, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s2.player(P0).mana_pool.get(ManaType::Blue), 1);
    let s = to_declare_attackers(&s);
    assert!(
        try_declare_attack(&s, P0, &[bears], P1).is_err(),
        "can't attack"
    );
}

/// Essence Warden: whenever another creature enters, you gain 1 life.
#[test]
fn essence_warden_gains_life_for_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ESSENCE_WARDEN])
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21);
}

/// Fa'adiyah Seer: draw and reveal; discard it unless it's a land.
#[test]
fn faadiyah_seer_keeps_lands() {
    let go = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[FAADIYAH_SEER])
            .library(P0, &[top, FOREST])
            .build();
        let seer = bf(&s, P0, &FAADIYAH_SEER);
        let i = ability_index(&s, seer, "Draw a card and reveal it");
        settle(&activate(&s, P0, seer, i, vec![], Payment::default()).unwrap())
    };
    let land = go(FOREST);
    assert_eq!(land.player(P0).hand.len(), 1);
    let spell = go(GRIZZLY_BEARS);
    assert_eq!(spell.player(P0).hand.len(), 0);
    assert!(spell.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Gaea's Anthem: creatures you control get +1/+1.
#[test]
fn gaeas_anthem_boosts_only_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GAEAS_ANTHEM, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(3));
    assert_eq!(s.power(bf(&s, P1, &GRIZZLY_BEARS)), Some(2));
}

/// Groundbreaker: trample, haste; sacrifice it at the beginning of the end
/// step.
#[test]
fn groundbreaker_is_sacrificed_at_end_of_turn() {
    let s = Scenario::new().battlefield(P0, &[GROUNDBREAKER]).build();
    let g = bf(&s, P0, &GROUNDBREAKER);
    assert_eq!((s.power(g), s.toughness(g)), (Some(6), Some(1)));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &GROUNDBREAKER).is_some());
}

/// Harmonize: draw three cards.
#[test]
fn harmonize_draws_three() {
    let s = Scenario::new()
        .hand(P0, &[HARMONIZE])
        .mana(P0, ManaType::Green, 4)
        .unknown_library(P0, 10)
        .build();
    let s = settle(&cast(&s, P0, &HARMONIZE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Healing Leaves: target player gains 3 life; or prevent the next 3 damage to
/// any target this turn.
#[test]
fn healing_leaves_has_two_modes() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .hand(P0, &[HEALING_LEAVES])
            .hand(P1, &[SHOCK])
            .mana(P0, ManaType::Green, 1)
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    let s = act(&build(), GameAction::pass(P1));
    let s = settle(&cast_mode(
        &s,
        P0,
        &HEALING_LEAVES,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P0).life, 23);
    let s = build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast_mode(
        &s,
        P0,
        &HEALING_LEAVES,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.player(P0).life, 20, "Shock's 2 damage prevented");
}

/// Hedge Troll: +1/+1 as long as you control a Plains; "{W}: Regenerate".
#[test]
fn hedge_troll_gets_bigger_with_a_plains() {
    let s = Scenario::new()
        .battlefield(P0, &[HEDGE_TROLL, PLAINS])
        .build();
    let t = bf(&s, P0, &HEDGE_TROLL);
    assert_eq!((s.power(t), s.toughness(t)), (Some(3), Some(3)));
    let s = Scenario::new()
        .battlefield(P0, &[HEDGE_TROLL, FOREST])
        .build();
    let t = bf(&s, P0, &HEDGE_TROLL);
    assert_eq!((s.power(t), s.toughness(t)), (Some(2), Some(2)));
}

/// Keen Sense: whenever enchanted creature deals damage to an opponent, you
/// may draw a card.
#[test]
fn keen_sense_draws_when_the_creature_hits_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &KEEN_SENSE, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mut s = settle(&hit_unblocked(&s, bears));
    for _ in 0..3 {
        s = match &s.pending {
            Some(Decision::EffectChoice { .. }) => option(&s, P0, 1),
            _ => break,
        };
    }
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Seal of Primordium: "Sacrifice this enchantment: Destroy target artifact
/// or enchantment."
#[test]
fn seal_of_primordium_destroys_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[SEAL_OF_PRIMORDIUM])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .build();
    let seal = bf(&s, P0, &SEAL_OF_PRIMORDIUM);
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, seal, "Destroy target artifact or enchantment");
    assert!(
        activate(
            &s,
            P0,
            seal,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            seal,
            i,
            vec![Target::Object(ring)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &SEAL_OF_PRIMORDIUM).is_some());
}
