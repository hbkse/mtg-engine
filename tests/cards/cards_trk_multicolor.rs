//! Behaviour tests for the multicolor Star Trek (TRK) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn refused_targets(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn tokens_named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// All Good Things...: "I, II, III — Draw two cards, then exile a card from
/// your hand. IV — If all cards exiled with this Saga share a card type, you
/// gain 10 life."
#[test]
fn all_good_things_gains_life_only_if_the_exiled_cards_share_a_type() {
    let run = |exiles: [OracleId; 2]| {
        let mut library = vec![];
        for _ in 0..12 {
            library.push(FOREST);
            library.push(BEAR_CUB);
        }
        let mut s = Scenario::new()
            .step(Step::Upkeep)
            .battlefield(P0, &[ALL_GOOD_THINGS])
            .library(P0, &library)
            .unknown_library(P1, 30)
            .build();
        for exile in exiles {
            s = advance_until(&s, |s| {
                s.turn.active_player == P0
                    && s.turn.step == Step::PrecombatMain
                    && !s.stack.is_empty()
            });
            s = resolve_top(&s);
            assert!(
                matches!(s.pending, Some(Decision::EffectChoice { .. })),
                "{:?} hand {} exile {} stack {}",
                s.pending,
                s.player(P0).hand.len(),
                s.exile.len(),
                s.stack.len()
            );
            let card = s
                .player(P0)
                .hand
                .iter()
                .copied()
                .find(|&c| s.object(c).unwrap().card.oracle_id.as_ref() == Some(&exile))
                .expect("a card of that kind in hand");
            s = choose(&s, P0, vec![card]);
            // Move on past this turn.
            s = advance_until(&s, |s| {
                s.turn.active_player == P1 && s.turn.step == Step::End
            });
        }
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
        });
        let life = s.player(P0).life;
        let s = resolve_top(&s);
        s.player(P0).life - life
    };
    assert_eq!(run([FOREST, FOREST]), 10);
    assert_eq!(run([FOREST, BEAR_CUB]), 0);
}

/// Cleveland Booker, Empath: "Landfall — Whenever a land you control enters,
/// create a 2/2 red and green Worm creature token with "This token can't
/// block." {8}: Creatures you control get +2/+0 until end of turn."
#[test]
fn cleveland_booker_makes_worms_and_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[CLEVELAND_BOOKER_EMPATH, BEAR_CUB])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let booker = s.find_on_battlefield(P0, &CLEVELAND_BOOKER_EMPATH).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, booker, "+2/+0");
    let pumped = resolve_top(&activate(&s, P0, booker, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (pumped.power(booker), pumped.power(bear)),
        (Some(4), Some(4))
    );
    let s = resolve_all(&play_land(&s, P0, &FOREST));
    let worms = tokens_named(&s, "Worm Token");
    assert_eq!(worms.len(), 1);
    assert_eq!(
        (s.power(worms[0]), s.toughness(worms[0])),
        (Some(2), Some(2))
    );
}

/// Constable Odo: "When Constable Odo enters, choose one — Tap target
/// creature an opponent controls and put two stun counters on it; or
/// investigate twice."
#[test]
fn constable_odo_stuns_or_investigates_twice() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 5)
        .hand(P0, &[CONSTABLE_ODO])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &CONSTABLE_ODO, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let stun = option(&s, P0, 0);
    assert!(refused_targets(&stun, bear), "an opponent's creature");
    let stun = resolve_top(&choose_targets(&stun, P0, vec![obj(angel)]));
    let o = stun.object(angel).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::Named("stun".into())), 2);
    let clues = resolve_top(&option(&s, P0, 1));
    assert_eq!(tokens_named(&clues, "Clue Token").len(), 2);
}

/// Dal R'El, Augment Orphan: "Landfall — Whenever a land you control enters,
/// add {R} or {G}. {3}, Sacrifice a land: Draw a card."
#[test]
fn dal_rel_adds_mana_on_landfall_and_sacrifices_lands_for_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[DAL_REL_AUGMENT_ORPHAN])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    // The choice between {R} and {G}: each gives exactly that one mana.
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    for (option_index, mana) in [(0, ManaType::Red), (1, ManaType::Green)] {
        let m = option(&s, P0, option_index);
        assert_eq!(m.player(P0).mana_pool.total(), 1);
        assert_eq!(m.player(P0).mana_pool.get(mana), 1, "option {option_index}");
    }
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 2
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only {{R}} or {{G}}"
    );
    let s = Scenario::new()
        .battlefield(P0, &[DAL_REL_AUGMENT_ORPHAN, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 3)
        .build();
    let dal = s.find_on_battlefield(P0, &DAL_REL_AUGMENT_ORPHAN).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, dal, "Sacrifice a land");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(forest)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, dal, i, vec![], pay).unwrap());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Daniels, Temporal Agent: "When Daniels enters, return target creature card
/// from your graveyard to your hand. {2}, Put this card from your graveyard
/// on the bottom of your library: You gain 2 life."
#[test]
fn daniels_returns_a_creature_and_gains_life_from_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .hand(P0, &[DANIELS_TEMPORAL_AGENT])
        .graveyard(P0, &[BEAR_CUB, SET_PHASERS_TO])
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let phasers = s.find_in_graveyard(P0, &SET_PHASERS_TO).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DANIELS_TEMPORAL_AGENT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused_targets(&s, phasers), "a creature card");
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    // From the graveyard.
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .graveyard(P0, &[DANIELS_TEMPORAL_AGENT])
        .unknown_library(P0, 2)
        .build();
    let card = s.find_in_graveyard(P0, &DANIELS_TEMPORAL_AGENT).unwrap();
    let i = ability_index(&s, card, "bottom of your library");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert!(s.find_in_graveyard(P0, &DANIELS_TEMPORAL_AGENT).is_none());
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(
        s.object(bottom).unwrap().card.oracle_id,
        Some(DANIELS_TEMPORAL_AGENT)
    );
}

/// Dathon, His Heart Open: "Whenever you cast an enchantment spell, draw a
/// card. If it's a Saga spell, Dathon deals 2 damage to each opponent. {2}:
/// Choose a counter on target enchantment you control. Put another counter
/// of that kind on it. Activate only as a sorcery."
#[test]
fn dathon_draws_for_enchantments_and_burns_for_sagas() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 3)
        .hand(P0, &[THOSE_OLD_SCIENTISTS, SUPPORT_MISSION, BEAR_CUB])
        .battlefield(P0, &[DATHON_HIS_HEART_OPEN])
        .unknown_library(P0, 8)
        .build();
    // A Saga: draw and 2 damage.
    let saga = resolve_top(&cast(
        &s,
        P0,
        &THOSE_OLD_SCIENTISTS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(saga.player(P1).life, 18);
    assert_eq!(saga.player(P0).hand.len(), 3, "2 left in hand, 1 drawn");
    // Another enchantment: draw only.
    let other = resolve_top(&cast(
        &s,
        P0,
        &SUPPORT_MISSION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(other.player(P1).life, 20);
    assert_eq!(other.player(P0).hand.len(), 3);
    // A creature spell: nothing.
    let bear = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(bear.stack.len(), 1);
}

/// Dathon: the activated ability copies a counter kind.
#[test]
fn dathon_adds_another_counter_of_a_kind_at_sorcery_speed() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[DATHON_HIS_HEART_OPEN, SUPPORT_MISSION])
        .counters(P0, &SUPPORT_MISSION, CounterKind::Named("quest".into()), 2)
        .build();
    let dathon = s.find_on_battlefield(P0, &DATHON_HIS_HEART_OPEN).unwrap();
    let mission = s.find_on_battlefield(P0, &SUPPORT_MISSION).unwrap();
    let i = ability_index(&s, dathon, "another counter");
    let s = resolve_top(
        &activate(&s, P0, dathon, i, vec![obj(mission)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(
        s.object(mission)
            .unwrap()
            .counter(&CounterKind::Named("quest".into())),
        3
    );
    // Not at instant speed.
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[DATHON_HIS_HEART_OPEN, SUPPORT_MISSION])
        .counters(P0, &SUPPORT_MISSION, CounterKind::Named("quest".into()), 2)
        .build();
    let s = if s.priority == Some(P1) {
        act(&s, GameAction::pass(P1))
    } else {
        s
    };
    let dathon = s.find_on_battlefield(P0, &DATHON_HIS_HEART_OPEN).unwrap();
    let mission = s.find_on_battlefield(P0, &SUPPORT_MISSION).unwrap();
    assert!(activate(&s, P0, dathon, i, vec![obj(mission)], Payment::from_pool()).is_err());
}

/// The Doctor, EMH: "When The Doctor enters, put a +1/+1 counter on target
/// creature. Then put a +1/+1 counter on each creature you control with a
/// counter on it."
#[test]
fn the_doctor_pumps_the_target_and_every_creature_with_a_counter() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 5)
        .hand(P0, &[THE_DOCTOR_EMH])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &THE_DOCTOR_EMH, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(plus(&s, bear), 2, "the target, twice");
    assert_eq!(plus(&s, angel), 2, "already had a counter");
    assert_eq!(plus(&s, lions), 0, "no counter on it");
}

/// The Duras Sisters: "When The Duras Sisters die, create a 2/1 red Klingon
/// Warrior creature token with haste."
#[test]
fn the_duras_sisters_leave_a_klingon_warrior() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[THE_DURAS_SISTERS])
        .build();
    let sisters = s.find_on_battlefield(P0, &THE_DURAS_SISTERS).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(sisters)],
        Payment::from_pool(),
    ));
    let warriors = tokens_named(&s, "Klingon Warrior Token");
    assert_eq!(warriors.len(), 1);
    assert!(s.has_keyword(warriors[0], Keyword::Haste));
    assert_eq!(
        (s.power(warriors[0]), s.toughness(warriors[0])),
        (Some(2), Some(1))
    );
}

/// D'Vana Tendi, Optimistic Ensign: "{T}: Untap another target permanent.
/// {3}: Surveil 1."
#[test]
fn dvana_tendi_untaps_another_permanent_and_surveils() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P0, &[DVANA_TENDI_OPTIMISTIC_ENSIGN])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .library(P0, &[PLAINS, FOREST])
        .build();
    let tendi = s
        .find_on_battlefield(P0, &DVANA_TENDI_OPTIMISTIC_ENSIGN)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let untap = ability_index(&s, tendi, "Untap another");
    assert!(
        activate(&s, P0, tendi, untap, vec![obj(tendi)], Payment::default()).is_err(),
        "another permanent"
    );
    let a =
        resolve_top(&activate(&s, P0, tendi, untap, vec![obj(bear)], Payment::default()).unwrap());
    assert!(!a.object(bear).unwrap().tapped);
    assert!(a.object(tendi).unwrap().tapped);
    let surveil = ability_index(&s, tendi, "Surveil");
    let b = resolve_top(&activate(&s, P0, tendi, surveil, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(b.pending, Some(Decision::EffectChoice { .. })));
    let top = *b.player(P0).library.first().unwrap();
    let b = choose(&b, P0, vec![top]);
    assert_eq!(b.player(P0).graveyard.len(), 1);
}

/// Gowron, Eager for Battle: "Whenever another creature dies, put a +1/+1
/// counter on Gowron. Sacrifice another creature: Gowron gains trample until
/// end of turn. If you sacrificed a Klingon this way, you draw a card and
/// lose 1 life."
#[test]
fn gowron_grows_and_draws_when_a_klingon_is_sacrificed() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[GOWRON_EAGER_FOR_BATTLE, THE_DURAS_SISTERS, BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .unknown_library(P0, 4)
            .build()
    };
    let sacrifice = |s: &GameState, victim: ObjectId| {
        let gowron = s.find_on_battlefield(P0, &GOWRON_EAGER_FOR_BATTLE).unwrap();
        let i = ability_index(s, gowron, "Sacrifice another");
        let pay = Payment {
            additional: vec![AdditionalCost::Sacrifice(victim)],
            ..Payment::from_pool()
        };
        resolve_all(&activate(s, P0, gowron, i, vec![], pay).unwrap())
    };
    let s = position();
    let gowron = s.find_on_battlefield(P0, &GOWRON_EAGER_FOR_BATTLE).unwrap();
    let sisters = s.find_on_battlefield(P0, &THE_DURAS_SISTERS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // A Klingon: trample, a card, 1 life, and a counter (it died).
    let k = sacrifice(&s, sisters);
    assert!(k.has_keyword(gowron, Keyword::Trample));
    assert_eq!(k.player(P0).hand.len(), 1);
    assert_eq!(k.player(P0).life, 19);
    assert_eq!(plus(&k, gowron), 1);
    // A Bear: trample and a counter only.
    let b = sacrifice(&s, bear);
    assert!(b.has_keyword(gowron, Keyword::Trample));
    assert_eq!(b.player(P0).hand.len(), 0);
    assert_eq!(b.player(P0).life, 20);
    assert_eq!(plus(&b, gowron), 1);
}

/// Gowron: an opponent's creature dying counts too.
#[test]
fn gowron_counts_any_creature_dying() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GOWRON_EAGER_FOR_BATTLE])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let gowron = s.find_on_battlefield(P0, &GOWRON_EAGER_FOR_BATTLE).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, gowron), 1);
}

/// Gray and Adira, Forever Joined: "At the beginning of combat on your turn,
/// if you've cast a noncreature spell this turn, create a token that's a copy
/// of target creature you control, except it isn't legendary. It gains haste
/// until end of turn. Sacrifice it at the beginning of the next end step."
#[test]
fn gray_and_adira_copies_a_creature_after_a_noncreature_spell() {
    let position = || {
        Scenario::new()
            .mana(P0, ManaType::Red, 1)
            .hand(P0, &[LIGHTNING_BOLT])
            .battlefield(
                P0,
                &[GRAY_AND_ADIRA_FOREVER_JOINED, SULU_SPACE_SWASHBUCKLER],
            )
            .battlefield(P1, &[SAVANNAH_LIONS])
            .build()
    };
    // No noncreature spell: no trigger.
    let s = advance_until(&position(), |s| s.turn.step == Step::EndOfCombat);
    assert!(tokens_named(&s, "Sulu, Space Swashbuckler").is_empty());
    let s = position();
    let sulu = s.find_on_battlefield(P0, &SULU_SPACE_SWASHBUCKLER).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(lions)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(sulu)]));
    let copies = tokens_named(&s, "Sulu, Space Swashbuckler");
    assert_eq!(copies.len(), 1);
    let copy = copies[0];
    assert!(s.has_keyword(copy, Keyword::Haste));
    assert!(
        !s.characteristics(copy)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary),
        "it isn't legendary"
    );
    let end = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let end = resolve_top(&end);
    assert!(
        tokens_named(&end, "Sulu, Space Swashbuckler").is_empty(),
        "sacrificed"
    );
}

/// Hemmer, Fixing What Is Broken: "During your turn, Spacecraft you control
/// have hexproof. Whenever Hemmer becomes tapped, draw a card, then discard a
/// card."
#[test]
fn hemmer_protects_spacecraft_on_your_turn_and_loots_when_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[HEMMER_FIXING_WHAT_IS_BROKEN, ENTERPRISE_NX_01])
        .build();
    let ship = s.find_on_battlefield(P0, &ENTERPRISE_NX_01).unwrap();
    assert!(s.has_keyword(ship, Keyword::Hexproof));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HEMMER_FIXING_WHAT_IS_BROKEN, ENTERPRISE_NX_01])
        .build();
    let ship = theirs.find_on_battlefield(P0, &ENTERPRISE_NX_01).unwrap();
    assert!(
        !theirs.has_keyword(ship, Keyword::Hexproof),
        "not your turn"
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HEMMER_FIXING_WHAT_IS_BROKEN])
        .hand(P0, &[BEAR_CUB])
        .unknown_library(P0, 4)
        .build();
    let hemmer = s
        .find_on_battlefield(P0, &HEMMER_FIXING_WHAT_IS_BROKEN)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[hemmer], P1));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Hit It!: "Creatures you control have haste. When this enchantment enters,
/// look at the top five cards of your library. Put a land card from among
/// them onto the battlefield tapped and the rest into your graveyard."
#[test]
fn hit_it_gives_haste_and_digs_for_a_land() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[HIT_IT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .library(
            P0,
            &[BEAR_CUB, FOREST, MOUNTAIN, SAVANNAH_LIONS, SWAMP, ISLAND],
        )
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &HIT_IT,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(!s.has_keyword(lions, Keyword::Haste), "only yours");
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(s.visible_to(forest, P1), "the top five are revealed");
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped, "tapped");
    // The rest of the top five are milled; the sixth stays.
    assert_eq!(
        s.player(P0).graveyard.len(),
        4,
        "the other four of the top five"
    );
    assert_eq!(s.player(P0).library.len(), 1);
}

/// The Inner Light: "I — Return target green or white creature card from your
/// graveyard to the battlefield. II — Choose target creature. Whenever it
/// deals combat damage to a player this turn, you draw that many cards. III —
/// You gain life equal to the greatest power among creatures you control.
/// Create a Treasure token."
#[test]
fn the_inner_light_reanimates_draws_and_gains_life() {
    // I
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[THE_INNER_LIGHT])
        .graveyard(P0, &[BEAR_CUB, TENACIOUS_DRONE, SET_PHASERS_TO])
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let drone = s.find_in_graveyard(P0, &TENACIOUS_DRONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_INNER_LIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused_targets(&s, drone), "a black creature");
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // II: the chosen creature draws cards equal to its combat damage.
    let s = Scenario::new()
        .battlefield(P0, &[THE_INNER_LIGHT, SERRA_ANGEL, SAVANNAH_LIONS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[angel, lions], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = resolve_all(&s);
    assert_eq!(
        s.player(P0).hand.len(),
        hand + 4,
        "only the chosen creature's 4 damage"
    );
    // III
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[THE_INNER_LIGHT, SERRA_ANGEL, SAVANNAH_LIONS])
        .counters(P0, &THE_INNER_LIGHT, CounterKind::lore(), 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 24, "greatest power is the Angel's 4");
    assert_eq!(tokens_named(&s, "Treasure Token").len(), 1);
}

/// Kirk, Commanding Officer: "Whenever you attack while creatures you control
/// have total power 8 or greater, exile the top card of your library. You may
/// play that card this turn. {2}, Sacrifice Kirk: Destroy target artifact or
/// enchantment."
#[test]
fn kirk_commanding_officer_exiles_a_card_to_play_and_destroys_permanents() {
    let attack_with = |others: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KIRK_COMMANDING_OFFICER])
            .battlefield(P0, others)
            .library(P0, &[FOREST, PLAINS])
            .build();
        let kirk = s.find_on_battlefield(P0, &KIRK_COMMANDING_OFFICER).unwrap();
        attack(&s, P0, &[kirk], P1)
    };
    // 3 + 4 + 2 = 9.
    let s = attack_with(&[SERRA_ANGEL, BEAR_CUB]);
    let s = resolve_all(&s);
    let forest = exiled(&s, &FOREST);
    assert_eq!(s.player(P0).library.len(), 1);
    // A land is played in a main phase.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // 3 + 4 = 7.
    let s = attack_with(&[SERRA_ANGEL]);
    assert!(s.stack.is_empty(), "total power 7");
    // The sacrifice ability.
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[KIRK_COMMANDING_OFFICER])
        .battlefield(P1, &[ENTERPRISE_NX_01, BEAR_CUB])
        .build();
    let kirk = s.find_on_battlefield(P0, &KIRK_COMMANDING_OFFICER).unwrap();
    let ship = s.find_on_battlefield(P1, &ENTERPRISE_NX_01).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, kirk, "Destroy target");
    assert!(activate(&s, P0, kirk, i, vec![obj(bear)], Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, kirk, i, vec![obj(ship)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &ENTERPRISE_NX_01).is_none());
    assert!(
        s.find_on_battlefield(P0, &KIRK_COMMANDING_OFFICER)
            .is_none(),
        "sacrificed"
    );
}

/// Live Long and Prosper: "This spell can't be countered. Double your life
/// total. Draw cards equal to the number of cards in your hand. You have no
/// maximum hand size until your next turn."
#[test]
fn live_long_and_prosper_doubles_life_and_the_hand() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Blue, 3)
        .hand(
            P0,
            &[LIVE_LONG_AND_PROSPER, BEAR_CUB, SAVANNAH_LIONS, FOREST],
        )
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = cast(&s, P0, &LIVE_LONG_AND_PROSPER, vec![], Payment::from_pool());
    assert_eq!(s.player(P0).hand.len(), 3, "three left in hand to count");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 40);
    assert_eq!(s.player(P0).hand.len(), 6, "three in hand, three drawn");
    assert_eq!(s.max_hand_size(P0).unwrap_or(usize::MAX), usize::MAX);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.turn.number > 1
    });
    assert_eq!(s.max_hand_size(P0), Some(7));
}

/// Rules 701.10d / 119.5: doubling a negative life total loses life (−3
/// becomes −6, alive under Georgiou's "you don't lose the game for having 0
/// or less life"), and 0 doubled stays 0.
#[test]
fn live_long_and_prosper_doubles_a_negative_or_zero_life_total() {
    let at = |life: i32| {
        let s = Scenario::new()
            .life(P0, life)
            .mana(P0, ManaType::White, 4)
            .mana(P0, ManaType::Blue, 3)
            .hand(P0, &[LIVE_LONG_AND_PROSPER])
            .battlefield(P0, &[GEORGIOU_TERRAN_EMPEROR])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &LIVE_LONG_AND_PROSPER,
            vec![],
            Payment::from_pool(),
        ))
        .player(P0)
        .life
    };
    assert_eq!(at(-3), -6, "loses 3 life");
    assert_eq!(at(0), 0);
}

/// Rule 701.10d: a negative life total doubled is life lost, which Exquisite
/// Blood sees.
#[test]
fn live_long_and_prosper_loses_life_for_exquisite_blood() {
    let s = Scenario::new()
        .life(P0, -5)
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Blue, 3)
        .hand(P0, &[LIVE_LONG_AND_PROSPER])
        .battlefield(P0, &[GEORGIOU_TERRAN_EMPEROR])
        .battlefield(P1, &[EXQUISITE_BLOOD])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = cast(&s, P0, &LIVE_LONG_AND_PROSPER, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (-10, 25));
}

/// "This spell can't be countered."
#[test]
fn live_long_and_prosper_cant_be_countered() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Blue, 2)
        .hand(P0, &[LIVE_LONG_AND_PROSPER])
        .hand(P1, &[COUNTERSPELL])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = cast(&s, P0, &LIVE_LONG_AND_PROSPER, vec![], Payment::from_pool());
    let spell = s.stack.last().unwrap().source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![obj(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "still on the stack");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 40);
}

/// Seven of Nine draws a card when you choose a modal spell's mode (rule
/// 700.17), not for a spell without modes.
#[test]
fn seven_of_nine_draws_when_you_face_a_dilemma() {
    let s = Scenario::new()
        .battlefield(P0, &[SEVEN_OF_NINE])
        .hand(P0, &[BOROS_CHARM, LIGHTNING_BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let bolted = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(
        bolted.stack.len(),
        0,
        "no trigger for a spell without modes"
    );
    let charm = s.find_in_hand(P0, &BOROS_CHARM).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, charm)
            .mode(1)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger is above the charm");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew a card");
}

/// Borg Cube: with no creature card exiled with it, its attack trigger
/// exiles the target creature; the next attack assimilates that card (rule
/// 701.72b) instead, under your control as a flying Borg artifact
/// creature (12+).
#[test]
fn borg_cube_exiles_then_assimilates() {
    let s = Scenario::new()
        .battlefield(P0, &[BORG_CUBE])
        .counters(P0, &BORG_CUBE, mtg_engine::mechanics::station::charge(), 12)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let cube = s.find_on_battlefield(P0, &BORG_CUBE).unwrap();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let to_attacks = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let s = attack(&to_attacks(&s), P0, &[cube], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.exile.iter().any(|id| s
            .object(*id)
            .is_some_and(|o| o.card.name == "Grizzly Bears")),
        "exiled with it"
    );
    // Its next attack (P0's next turn) assimilates the exiled card.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cube], P1);
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = resolve_top(&s);
    let bear = s
        .find_on_battlefield(P0, &GRIZZLY_BEARS)
        .expect("assimilated");
    assert!(s.characteristics(bear).unwrap().has_subtype("Borg"));
    assert_eq!(s.power(bear), Some(3));
    assert!(
        s.has_keyword(bear, Keyword::Flying),
        "12+: artifact creatures fly"
    );
}

/// The City on the Edge of Forever: I phases out every artifact and
/// creature and makes a Human whose "Permanents can't phase in" keeps them
/// out (rule 702.26a); II draws two and drains everyone 2; III sacrifices
/// the Human for 5 life, and the phased-out permanents return in their
/// controllers' next untap steps.
#[test]
fn the_city_on_the_edge_of_forever_holds_everything_out_of_phase() {
    let s = Scenario::new()
        .hand(P0, &[THE_CITY_ON_THE_EDGE_OF_FOREVER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 4)
        .library(P0, &[ISLAND; 8])
        .library(P1, &[ISLAND; 8])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let phased = |s: &GameState, id| s.object(id).is_some_and(|o| o.zone == Zone::PhasedOut);
    let s = cast(
        &s,
        P0,
        &THE_CITY_ON_THE_EDGE_OF_FOREVER,
        vec![],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty() && phased(s, mine));
    assert!(phased(&s, theirs));
    let human = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Human Token")
        .expect("the Human token")
        .id;
    // P1's untap step: their Bear can't phase in.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(phased(&s, theirs), "permanents can't phase in");
    // P0's turn 3: chapter II.
    let life = s.player(P1).life;
    let s = advance_until(&s, |s| {
        s.turn.number == 3
            && s.turn.step == Step::PrecombatMain
            && s.stack.is_empty()
            && s.priority == Some(P0)
    });
    assert!(phased(&s, mine), "still out in P0's untap step");
    assert_eq!(s.player(P1).life, life - 2);
    assert_eq!(s.player(P0).life, 18);
    // Turn 5: chapter III sacrifices the Human (the only creature token).
    let s = advance_until(&s, |s| {
        s.turn.number == 5
            && s.turn.step == Step::PrecombatMain
            && s.stack.is_empty()
            && s.priority == Some(P0)
    });
    assert!(s.object(human).is_none_or(|o| !o.is_on_battlefield()));
    assert_eq!(s.player(P0).life, 23);
    // P1's next untap step: their Bear phases in.
    let s = advance_until(&s, |s| s.turn.number == 6 && s.turn.step == Step::Upkeep);
    assert!(!phased(&s, theirs));
}

/// Seven of Nine doesn't trigger on an opponent's choice of modes.
#[test]
fn seven_of_nine_ignores_an_opponents_dilemma() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SEVEN_OF_NINE])
        .hand(P1, &[BOROS_CHARM])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 1)
        .build();
    let charm = s.find_in_hand(P1, &BOROS_CHARM).unwrap();
    let s = act(
        &s,
        GameAction::cast(P1, charm)
            .mode(1)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Kira Nerys, Firebrand: while it attacks, a creature flashed in enters
/// tapped and attacking (rules 614.1c, 508.4) and gets +1/+1; before
/// combat, a creature enters as usual.
#[test]
fn kira_nerys_has_creatures_enter_tapped_and_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[KIRA_NERYS_FIREBRAND])
        .battlefield(P0, &[FOREST; 8])
        .hand(P0, &[KING_CHEETAH, KING_CHEETAH])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let kira = s.find_on_battlefield(P0, &KIRA_NERYS_FIREBRAND).unwrap();
    assert!(s.has_keyword(kira, Keyword::Trample));
    let forests: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.oracle_id == Some(FOREST))
        })
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KING_CHEETAH,
        vec![],
        Payment::tap(&forests[..4]),
    ));
    let first = s.find_on_battlefield(P0, &KING_CHEETAH).unwrap();
    assert!(!s.object(first).unwrap().tapped, "nothing attacks yet");
    let s = resolve_top(&s);
    assert_eq!(s.power(first), Some(4), "+1/+1 until end of turn");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[kira], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KING_CHEETAH,
        vec![],
        Payment::tap(&forests[4..]),
    ));
    let cheetah = s
        .battlefield
        .iter()
        .copied()
        .find(|id| {
            *id != first
                && s.object(*id)
                    .is_some_and(|o| o.card.oracle_id == Some(KING_CHEETAH))
        })
        .expect("the second Cheetah");
    let o = s.object(cheetah).unwrap();
    assert!(o.tapped, "enters tapped");
    assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    let s = resolve_top(&s);
    assert_eq!(s.power(cheetah), Some(4));
}

fn count_of(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(id))
        .count()
}

/// Resolves the stack until it is empty or a decision is pending.
fn drain(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// A creature with these creature types, for counting types.
fn typed(id: &str, types: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(id), id, "{1}", types, 1, 1)
}

/// Answers the pending "order the cards on the bottom" with the cards in
/// the listed order (reversed when `reverse`).
fn order_bottom(s: &GameState, reverse: bool) -> GameState {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected an ordering, got {:?}", s.pending);
    };
    let mut cards = cards.clone();
    if reverse {
        cards.reverse();
    }
    choose(s, P0, cards)
}

/// Locutus, the One Who Speaks: "Artifact creatures you control get +1/+1."
#[test]
fn locutus_pumps_artifact_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCUTUS_THE_ONE_WHO_SPEAKS, VEXING_DRONE, BEAR_CUB])
        .battlefield(P1, &[VEXING_DRONE])
        .build();
    let locutus = s
        .find_on_battlefield(P0, &LOCUTUS_THE_ONE_WHO_SPEAKS)
        .unwrap();
    let drone = s.find_on_battlefield(P0, &VEXING_DRONE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &VEXING_DRONE).unwrap();
    assert_eq!(s.power(locutus), Some(2), "itself, an artifact creature");
    assert_eq!(s.power(drone), Some(3));
    assert_eq!(s.power(bear), Some(2), "not an artifact");
    assert_eq!(s.power(theirs), Some(2), "not yours");
}

/// Locutus: "{W}{B}, Discard this card: It deals 2 damage to target
/// creature. You gain 2 life."
#[test]
fn locutus_channels_from_hand_for_damage_and_life() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .hand(P0, &[LOCUTUS_THE_ONE_WHO_SPEAKS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand(P0, &LOCUTUS_THE_ONE_WHO_SPEAKS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, card, "Discard this card");
    assert!(
        activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature"
    );
    let s =
        resolve_top(&activate(&s, P0, card, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).graveyard.len(), 1, "discarded");
}

/// Lore, Positronic Provocateur: "When Lore enters, choose one — target
/// creature gets +1/+0 until end of turn and can't be blocked this turn; or
/// surveil 2."
#[test]
fn lore_makes_a_creature_unblockable_or_surveils() {
    let position = || {
        Scenario::new()
            .mana(P0, ManaType::Blue, 3)
            .hand(P0, &[LORE_POSITRONIC_PROVOCATEUR])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[PLAINS, FOREST, ISLAND])
            .build()
    };
    let s = position();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LORE_POSITRONIC_PROVOCATEUR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    // Mode one: +1/+0 and can't be blocked.
    let m1 = choose_targets(&option(&s, P0, 0), P0, vec![obj(bear)]);
    let m1 = resolve_top(&m1);
    assert_eq!(m1.power(bear), Some(3));
    assert_eq!(m1.toughness(bear), Some(2));
    let m1 = advance_until(&m1, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let a = attack(&m1, P0, &[bear], P1);
    let a = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = apply(
        &a,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: theirs,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(block.is_err(), "can't be blocked");
    // Mode two: surveil 2.
    let m2 = resolve_top(&option(&s, P0, 1));
    assert!(matches!(
        m2.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let top = *m2.player(P0).library.first().unwrap();
    let m2 = choose(&m2, P0, vec![top]);
    assert_eq!(m2.player(P0).graveyard.len(), 1);
}

/// L'Rell, Fierce Visionary: "At the beginning of combat on your turn,
/// create a 2/1 red Klingon Warrior creature token with haste. Sacrifice it
/// at the beginning of the next end step."
#[test]
fn lrell_makes_a_klingon_warrior_that_is_sacrificed_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[LRELL_FIERCE_VISIONARY])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let warriors = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Klingon Warrior Token")
            .count()
    };
    assert_eq!(warriors(&s), 1);
    let w = s
        .permanents()
        .find(|o| o.card.name == "Klingon Warrior Token")
        .unwrap()
        .id;
    assert!(s.has_keyword(w, Keyword::Haste));
    assert_eq!((s.power(w), s.toughness(w)), (Some(2), Some(1)));
    // An opponent's beginning of combat makes nothing: it's "your turn".
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(
        warriors(&s),
        0,
        "sacrificed at the beginning of the end step"
    );
    assert_eq!(count_of(&s, P0, &LRELL_FIERCE_VISIONARY), 1);
}

/// L'Rell: "{2}, Sacrifice another creature or artifact: Surveil 1."
#[test]
fn lrell_sacrifices_another_creature_or_artifact_to_surveil() {
    let position = || {
        Scenario::new()
            .mana(P0, ManaType::Colorless, 2)
            .battlefield(P0, &[LRELL_FIERCE_VISIONARY, BEAR_CUB, ENTERPRISE_NX_01])
            .library(P0, &[PLAINS, FOREST])
            .build()
    };
    let s = position();
    let lrell = s.find_on_battlefield(P0, &LRELL_FIERCE_VISIONARY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ship = s.find_on_battlefield(P0, &ENTERPRISE_NX_01).unwrap();
    let i = ability_index(&s, lrell, "Surveil 1");
    let sac = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    // A creature, or a noncreature artifact.
    for fodder in [bear, ship] {
        let s = position();
        let s = resolve_top(&activate(&s, P0, lrell, i, vec![], sac(fodder)).unwrap());
        assert!(s.object(fodder).is_none_or(|o| o.zone != Zone::Battlefield));
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Surveil { .. },
                ..
            })
        ));
    }
    // Not itself.
    assert!(activate(&s, P0, lrell, i, vec![], sac(lrell)).is_err());
}

/// Mirror Universe Intrusion: "Create a token that's a copy of target
/// creature an opponent controls, except it has menace. If this spell was
/// kicked, instead for each creature target opponent controls, create a
/// token that's a copy of that creature, except it has menace."
#[test]
fn mirror_universe_intrusion_copies_one_creature_or_all_when_kicked() {
    let position = || {
        Scenario::new()
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Colorless, 5)
            .hand(P0, &[MIRROR_UNIVERSE_INTRUSION])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
            .build()
    };
    let s = position();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Unkicked: a creature an opponent controls, not your own.
    let c = cast(
        &s,
        P0,
        &MIRROR_UNIVERSE_INTRUSION,
        vec![obj(angel)],
        Payment::from_pool(),
    );
    let refused = try_cast(
        &s,
        P0,
        &MIRROR_UNIVERSE_INTRUSION,
        vec![obj(mine)],
        Payment::from_pool(),
    );
    assert!(refused.is_err(), "an opponent's creature");
    let c = resolve_top(&c);
    assert_eq!(count_of(&c, P0, &SERRA_ANGEL), 1);
    let token = c
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Serra Angel")
        .unwrap()
        .id;
    assert!(c.object(token).unwrap().card.is_token);
    assert!(c.has_keyword(token, Keyword::Menace));
    assert!(c.has_keyword(token, Keyword::Flying), "a copy");
    assert_eq!(count_of(&c, P0, &GRIZZLY_BEARS), 0, "one copy only");
    // Kicked: target opponent; a copy of each creature they control.
    let kicked = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let k = cast(
        &s,
        P0,
        &MIRROR_UNIVERSE_INTRUSION,
        vec![Target::Player(P1)],
        kicked,
    );
    let k = resolve_top(&k);
    assert_eq!(count_of(&k, P0, &SERRA_ANGEL), 1);
    assert_eq!(count_of(&k, P0, &GRIZZLY_BEARS), 1);
    assert_eq!(count_of(&k, P0, &BEAR_CUB), 1, "mine isn't copied");
    for name in ["Serra Angel", "Grizzly Bears"] {
        let t = k
            .permanents()
            .find(|o| o.controller == P0 && o.card.name == name)
            .unwrap()
            .id;
        assert!(k.has_keyword(t, Keyword::Menace), "{name}");
    }
}

fn nog_position(types: usize) -> GameState {
    let _ = types;
    Scenario::new()
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P0, &[NOG_AMBITIOUS_CADET])
        .unknown_library(P0, 5)
        .build()
}

/// Nog, Ambitious Cadet: "{1}: If Nog is a Rogue, he becomes a Ferengi Scout
/// with base power and toughness 3/4 and gains 'Whenever Nog becomes tapped,
/// surveil 2.' {3}: If Nog is a Scout, he becomes a Ferengi Officer and
/// gains 'You may play lands from your graveyard' and 'You may play an
/// additional land on each of your turns.'"
#[test]
fn nog_grows_up_from_rogue_to_scout_to_officer() {
    let s = nog_position(0);
    let nog = s.find_on_battlefield(P0, &NOG_AMBITIOUS_CADET).unwrap();
    assert!(s.has_keyword(nog, Keyword::Menace));
    assert_eq!((s.power(nog), s.toughness(nog)), (Some(2), Some(2)));
    let ch = s.characteristics(nog).unwrap();
    assert!(ch.has_subtype("Rogue") && ch.has_subtype("Ferengi"));
    let one = ability_index(&s, nog, "{1}: If Nog is a Rogue");
    let three = ability_index(&s, nog, "{3}: If Nog is a Scout");
    // Not a Scout yet: the {3} ability does nothing.
    let s0 = resolve_top(&activate(&s, P0, nog, three, vec![], Payment::from_pool()).unwrap());
    assert!(s0.characteristics(nog).unwrap().has_subtype("Rogue"));
    assert_eq!(s0.power(nog), Some(2));
    // {1}: a Ferengi Scout, 3/4.
    let s1 = resolve_top(&activate(&s, P0, nog, one, vec![], Payment::from_pool()).unwrap());
    let ch = s1.characteristics(nog).unwrap();
    assert!(ch.has_subtype("Scout") && ch.has_subtype("Ferengi") && !ch.has_subtype("Rogue"));
    assert_eq!((s1.power(nog), s1.toughness(nog)), (Some(3), Some(4)));
    // Permanent: it lasts into the next turn's cleanup (no duration).
    // Now a Scout, the {1} ability does nothing more.
    let s1b = resolve_top(&activate(&s1, P0, nog, one, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s1b.power(nog), Some(3));
    // {3}: a Ferengi Officer.
    let s2 = resolve_top(&activate(&s1, P0, nog, three, vec![], Payment::from_pool()).unwrap());
    let ch = s2.characteristics(nog).unwrap();
    assert!(ch.has_subtype("Officer") && ch.has_subtype("Ferengi") && !ch.has_subtype("Scout"));
    // The base 3/4 stays.
    assert_eq!((s2.power(nog), s2.toughness(nog)), (Some(3), Some(4)));
}

/// Nog: lands from the graveyard and an additional land drop once an Officer.
#[test]
fn nog_the_officer_plays_lands_from_the_graveyard_and_an_extra_land() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P0, &[NOG_AMBITIOUS_CADET])
        .graveyard(P0, &[FOREST])
        .hand(P0, &[PLAINS, ISLAND])
        .unknown_library(P0, 5)
        .build();
    let nog = s.find_on_battlefield(P0, &NOG_AMBITIOUS_CADET).unwrap();
    let forest = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .unwrap();
    // As a Rogue: a land from the graveyard isn't playable.
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let one = ability_index(&s, nog, "{1}: If Nog is a Rogue");
    let three = ability_index(&s, nog, "{3}: If Nog is a Scout");
    let s = resolve_top(&activate(&s, P0, nog, one, vec![], Payment::from_pool()).unwrap());
    // As a Scout: still not.
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&activate(&s, P0, nog, three, vec![], Payment::from_pool()).unwrap());
    // As an Officer: the graveyard land, then an additional land from hand.
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = play_land(&s, P0, &PLAINS);
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
    let i = s.find_in_hand(P0, &ISLAND).unwrap();
    assert!(
        apply(&s, GameAction::play_land(P0, i).build(), &ApplyFlags::NONE).is_err(),
        "only one additional land"
    );
}

/// Nog: "Whenever Nog becomes tapped, surveil 2" once a Scout.
#[test]
fn nog_the_scout_surveils_when_he_becomes_tapped() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .battlefield(P0, &[NOG_AMBITIOUS_CADET])
        .library(P0, &[PLAINS, FOREST, ISLAND])
        .build();
    let nog = s.find_on_battlefield(P0, &NOG_AMBITIOUS_CADET).unwrap();
    let one = ability_index(&s, nog, "{1}: If Nog is a Rogue");
    let s = resolve_top(&activate(&s, P0, nog, one, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let a = attack(&s, P0, &[nog], P1);
    assert!(a.object(nog).unwrap().tapped);
    let a = drain(&a);
    assert!(
        matches!(
            a.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Surveil { .. },
                ..
            })
        ),
        "{:?}",
        a.pending
    );
}

/// Phlox, Unorthodox Doctor: "Trample. Whenever a creature you control with
/// a counter on it deals combat damage to a player, draw a card."
#[test]
fn phlox_draws_for_each_creature_with_a_counter_that_connects() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PHLOX_UNORTHODOX_DOCTOR, BEAR_CUB, GRIZZLY_BEARS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(
            P0,
            &PHLOX_UNORTHODOX_DOCTOR,
            CounterKind::Named("quest".into()),
            1,
        )
        .unknown_library(P0, 5)
        .build();
    let phlox = s.find_on_battlefield(P0, &PHLOX_UNORTHODOX_DOCTOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(phlox, Keyword::Trample));
    // Only the creature with a counter draws: two with (Phlox, the Cub),
    // none for the one without.
    let a = attack(&s, P0, &[bear, grizzly], P1);
    let a = advance_until(&a, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(a.player(P0).hand.len(), 1, "one counter creature connected");
    let a2 = attack(&s, P0, &[bear, phlox], P1);
    let a2 = advance_until(&a2, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(a2.player(P0).hand.len(), 2, "each draws");
    // Without a counter: nothing.
    let a3 = attack(&s, P0, &[grizzly], P1);
    let a3 = advance_until(&a3, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(a3.player(P0).hand.len(), 0);
}

/// Phlox: a blocked creature with a counter deals no damage to a player.
#[test]
fn phlox_does_not_draw_when_the_creature_is_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PHLOX_UNORTHODOX_DOCTOR, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let a = attack(&s, P0, &[bear], P1);
    let a = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let a = act(
        &a,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: angel,
                attacker: bear,
            }],
        )
        .build(),
    );
    let a = advance_until(&a, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(a.player(P0).hand.len(), 0);
}

/// A Sarek position: `others` as extra creatures with the given types.
fn sarek_position(others: &[(&str, &[&str])]) -> GameState {
    let mut s = Scenario::new()
        .battlefield(P0, &[SAREK_FEDERATION_AMBASSADOR])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6);
    for (name, types) in others {
        s = s.permanent(P0, typed(name, types));
    }
    let s = s.build();
    advance_until(&s, |s| !s.stack.is_empty())
}

/// Sarek, Federation Ambassador: "Federation — At the beginning of combat on
/// your turn, draw a card for every five creature types among non-Borg
/// creatures you control. If you draw three or more cards this way, put two
/// +1/+1 counters on each creature you control."
#[test]
fn sarek_draws_a_card_for_every_five_creature_types() {
    // Sarek alone: Vulcan and Advisor.
    let s = resolve_top(&sarek_position(&[]));
    assert_eq!(s.player(P0).hand.len(), 0);
    // Five types: one card, and no counters.
    let s = resolve_top(&sarek_position(&[("t-a", &["Elf", "Goblin", "Zombie"])]));
    assert_eq!(s.player(P0).hand.len(), 1);
    let sarek = s
        .find_on_battlefield(P0, &SAREK_FEDERATION_AMBASSADOR)
        .unwrap();
    assert_eq!(plus(&s, sarek), 0);
    // Duplicate types count once: Elf again adds nothing.
    let s = resolve_top(&sarek_position(&[
        ("t-a", &["Elf", "Goblin", "Zombie"]),
        ("t-b", &["Elf", "Goblin"]),
    ]));
    assert_eq!(s.player(P0).hand.len(), 1);
    // Ten types: two cards, still no counters.
    let s = resolve_top(&sarek_position(&[
        ("t-a", &["Elf", "Goblin", "Zombie", "Vampire", "Wizard"]),
        ("t-b", &["Warrior", "Soldier", "Cleric"]),
    ]));
    assert_eq!(s.player(P0).hand.len(), 2);
    let sarek = s
        .find_on_battlefield(P0, &SAREK_FEDERATION_AMBASSADOR)
        .unwrap();
    assert_eq!(plus(&s, sarek), 0);
}

/// Sarek: three or more cards drawn this way put two +1/+1 counters on each
/// creature you control.
#[test]
fn sarek_with_fifteen_types_draws_three_and_grows_the_team() {
    let s = resolve_top(&sarek_position(&[
        ("t-a", &["Elf", "Goblin", "Zombie", "Vampire", "Wizard"]),
        ("t-b", &["Warrior", "Soldier", "Cleric", "Rogue", "Beast"]),
        ("t-c", &["Bird", "Dragon", "Knight"]),
    ]));
    assert_eq!(s.player(P0).hand.len(), 3);
    for o in s.permanents().filter(|o| o.controller == P0) {
        assert_eq!(plus(&s, o.id), 2, "{}", o.card.name);
    }
}

/// Sarek: Borg creatures are ignored entirely.
#[test]
fn sarek_ignores_borg_creatures() {
    // The Borg's other types don't count; Sarek alone has two types.
    let s = resolve_top(&sarek_position(&[(
        "t-borg",
        &["Borg", "Elf", "Goblin", "Zombie", "Vampire"],
    )]));
    assert_eq!(s.player(P0).hand.len(), 0);
    // But a type a non-Borg creature also has counts.
    let s = resolve_top(&sarek_position(&[
        ("t-borg", &["Borg", "Elf", "Goblin"]),
        ("t-elf", &["Elf", "Zombie"]),
    ]));
    // Vulcan, Advisor, Elf, Zombie: four.
    assert_eq!(s.player(P0).hand.len(), 0);
    let s = resolve_top(&sarek_position(&[
        ("t-borg", &["Borg", "Elf", "Goblin"]),
        ("t-elf", &["Elf", "Zombie", "Wizard"]),
    ]));
    assert_eq!(s.player(P0).hand.len(), 1, "five types");
}

/// Spock, Always Your Friend: "When Spock enters, look at the top four cards
/// of your library. You may reveal a noncreature, nonland card from among
/// them and put it into your hand. Put the rest on the bottom of your
/// library in any order."
#[test]
fn spock_takes_a_noncreature_nonland_card_from_the_top_four() {
    let position = || {
        Scenario::new()
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .hand(P0, &[SPOCK_ALWAYS_YOUR_FRIEND])
            .library(
                P0,
                &[SERRA_ANGEL, FOREST, LIGHTNING_BOLT, GRIZZLY_BEARS, SHOCK],
            )
            .build()
    };
    let s = position();
    let s = drain(&cast(
        &s,
        P0,
        &SPOCK_ALWAYS_YOUR_FRIEND,
        vec![],
        Payment::from_pool(),
    ));
    let s = drain(&s);
    let player = match &s.pending {
        Some(Decision::EffectChoice { player, .. }) => *player,
        other => panic!("expected a choice, got {other:?}"),
    };
    let bolt = s
        .player(player)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&LIGHTNING_BOLT))
        .unwrap();
    let forest = s
        .player(player)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land"
    );
    let t = choose(&s, P0, vec![bolt]);
    assert!(t.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    // The other three go to the bottom, in the order chosen.
    let t = order_bottom(&t, false);
    assert_eq!(t.player(P0).library.len(), 4);
    assert_eq!(
        t.object(t.player(P0).library[0])
            .unwrap()
            .card
            .oracle_id
            .as_ref(),
        Some(&SHOCK)
    );
}

/// Spock: declining takes nothing.
#[test]
fn spock_may_decline_the_card() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[SPOCK_ALWAYS_YOUR_FRIEND])
        .library(
            P0,
            &[SERRA_ANGEL, FOREST, LIGHTNING_BOLT, GRIZZLY_BEARS, SHOCK],
        )
        .build();
    let s = drain(&cast(
        &s,
        P0,
        &SPOCK_ALWAYS_YOUR_FRIEND,
        vec![],
        Payment::from_pool(),
    ));
    let s = drain(&s);
    let s = choose(&s, P0, vec![]);
    let s = order_bottom(&s, true);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_none());
    let lib = &s.player(P0).library;
    assert_eq!(lib.len(), 5, "everything stays in the library");
    // The Shock was fifth: now first; the four looked at are on the bottom.
    assert_eq!(
        s.object(lib[0]).unwrap().card.oracle_id.as_ref(),
        Some(&SHOCK)
    );
}

/// The Traveler: "Reach, vigilance. Strange new worlds — The Traveler's power
/// is equal to the number of differently named lands you control."
#[test]
fn the_traveler_counts_differently_named_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_TRAVELER, FOREST, FOREST, ISLAND, PLAINS, PLAINS])
        .battlefield(P1, &[MOUNTAIN, SWAMP])
        .build();
    let t = s.find_on_battlefield(P0, &THE_TRAVELER).unwrap();
    assert!(s.has_keyword(t, Keyword::Reach) && s.has_keyword(t, Keyword::Vigilance));
    assert_eq!(
        s.power(t),
        Some(3),
        "Forest, Island, Plains: not yours, not twice"
    );
    assert_eq!(s.toughness(t), Some(3));
    let none = Scenario::new().battlefield(P0, &[THE_TRAVELER]).build();
    let t = none.find_on_battlefield(P0, &THE_TRAVELER).unwrap();
    assert_eq!(none.power(t), Some(0));
}

/// Vash, Freelance Archaeologist: "At the beginning of your upkeep, surveil
/// 1."
#[test]
fn vash_surveils_at_your_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[VASH_FREELANCE_ARCHAEOLOGIST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty() && s.turn.number == 2);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Vash: "Whenever a card leaves your graveyard, draw a card. This ability
/// triggers only once each turn."
#[test]
fn vash_draws_once_each_turn_when_a_card_leaves_your_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(
            P0,
            &[
                VASH_FREELANCE_ARCHAEOLOGIST,
                CYBERNETIC_SPECIALIST,
                CYBERNETIC_SPECIALIST,
            ],
        )
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .graveyard(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .build();
    let specs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&CYBERNETIC_SPECIALIST))
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, specs[0], "bottom of your library");
    let gy: Vec<ObjectId> = s.player(P0).graveyard.clone();
    let one = |s: &GameState, spec: ObjectId, card: ObjectId| {
        drain(&resolve_top(
            &activate(s, P0, spec, i, vec![obj(card)], Payment::from_pool()).unwrap(),
        ))
    };
    let s = {
        let a = activate(&s, P0, specs[0], i, vec![obj(gy[0])], Payment::from_pool()).unwrap();
        drain(&a)
    };
    assert_eq!(s.player(P0).hand.len(), 1, "drew");
    let s2 = {
        let _ = &one;
        let a = activate(&s, P0, specs[1], i, vec![obj(gy[1])], Payment::from_pool()).unwrap();
        drain(&a)
    };
    assert_eq!(s2.player(P0).hand.len(), 1, "only once each turn");
}

/// Worf, Honor-Bound Warrior: "Whenever you attack while creatures you
/// control have total power 8 or greater, double Worf's power until end of
/// turn."
#[test]
fn worf_doubles_his_power_when_you_attack_with_total_power_eight() {
    let position = |others: &[OracleId]| {
        let mut ids = vec![WORF_HONOR_BOUND_WARRIOR];
        ids.extend_from_slice(others);
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &ids)
            .counters(
                P0,
                &WORF_HONOR_BOUND_WARRIOR,
                CounterKind::PlusOnePlusOne,
                2,
            )
            .unknown_library(P0, 3)
            .build()
    };
    // Worf 3 + Serra Angel 4 + Bear Cub 2 = 9.
    let s = position(&[SERRA_ANGEL, BEAR_CUB]);
    let worf = s
        .find_on_battlefield(P0, &WORF_HONOR_BOUND_WARRIOR)
        .unwrap();
    assert_eq!(s.power(worf), Some(3));
    let a = drain(&attack(&s, P0, &[worf], P1));
    assert_eq!(a.power(worf), Some(6), "doubled");
    // Worf 3 + Serra Angel 4 = 7: no trigger.
    let s = position(&[SERRA_ANGEL]);
    let worf = s
        .find_on_battlefield(P0, &WORF_HONOR_BOUND_WARRIOR)
        .unwrap();
    let a = drain(&attack(&s, P0, &[worf], P1));
    assert_eq!(a.power(worf), Some(3));
    // "Whenever you attack": Worf needn't attack himself, and the total is
    // over every creature you control, not only the attackers.
    let s = position(&[SERRA_ANGEL, BEAR_CUB]);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let worf = s
        .find_on_battlefield(P0, &WORF_HONOR_BOUND_WARRIOR)
        .unwrap();
    let a = drain(&attack(&s, P0, &[angel], P1));
    assert_eq!(a.power(worf), Some(6), "Worf stayed home and still doubled");
}

/// Worf: "Tap two untapped artifacts and/or creatures you control: Put a
/// +1/+1 counter on Worf. Activate only as a sorcery."
#[test]
fn worf_taps_two_untapped_permanents_for_a_counter_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[WORF_HONOR_BOUND_WARRIOR, BEAR_CUB, ENTERPRISE_NX_01, FOREST],
        )
        .build();
    let worf = s
        .find_on_battlefield(P0, &WORF_HONOR_BOUND_WARRIOR)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ship = s.find_on_battlefield(P0, &ENTERPRISE_NX_01).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, worf, "Tap two untapped");
    let tap = |ids: &[ObjectId]| Payment {
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::from_pool()
    };
    // A creature and a (noncreature) artifact.
    let t = resolve_top(&activate(&s, P0, worf, i, vec![], tap(&[bear, ship])).unwrap());
    assert_eq!(plus(&t, worf), 1);
    assert!(t.object(bear).unwrap().tapped && t.object(ship).unwrap().tapped);
    // Worf himself may be tapped for it.
    let t = resolve_top(&activate(&s, P0, worf, i, vec![], tap(&[worf, bear])).unwrap());
    assert_eq!(plus(&t, worf), 1);
    // Not a land, and not just one permanent.
    assert!(activate(&s, P0, worf, i, vec![], tap(&[bear, forest])).is_err());
    assert!(activate(&s, P0, worf, i, vec![], tap(&[bear])).is_err());
    // Not a tapped one.
    let t1 = resolve_top(&activate(&s, P0, worf, i, vec![], tap(&[bear, ship])).unwrap());
    assert!(activate(&t1, P0, worf, i, vec![], tap(&[bear, worf])).is_err());
    // Sorcery speed: not in the beginning of combat.
    let c = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(activate(&c, P0, worf, i, vec![], tap(&[bear, ship])).is_err());
}

/// Year of Hell: "I, II, III — Each player draws a card. This Saga deals 2
/// damage to each player."
#[test]
fn year_of_hell_draws_and_damages_each_player_every_chapter() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[YEAR_OF_HELL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &YEAR_OF_HELL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
    assert_eq!(count_of(&s, P0, &YEAR_OF_HELL), 1);
}

/// Year of Hell: the last chapter, then it's sacrificed.
#[test]
fn year_of_hell_chapter_three_then_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[YEAR_OF_HELL])
        .counters(P0, &YEAR_OF_HELL, CounterKind::Named("lore".into()), 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
    let s = drain(&s);
    assert_eq!(count_of(&s, P0, &YEAR_OF_HELL), 0, "sacrificed after III");
}

fn exiled_card(s: &GameState, owner: PlayerId, card: &OracleId) -> ObjectId {
    s.exile
        .iter()
        .copied()
        .find(|id| {
            let o = s.object(*id).unwrap();
            o.owner == owner && o.card.oracle_id.as_ref() == Some(card)
        })
        .unwrap()
}

/// Zero, Incorporeal Sensate: "Lifelink. When Zero enters, look at target
/// opponent's hand. You may exile a nonland card from it. For as long as that
/// card remains exiled, its owner may play it. A spell cast this way costs
/// {2} more to cast."
#[test]
fn zero_exiles_a_nonland_card_its_owner_may_play_for_two_more() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .hand(P0, &[ZERO_INCORPOREAL_SENSATE])
        .hand(P1, &[LIGHTNING_BOLT, ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZERO_INCORPOREAL_SENSATE,
        vec![],
        Payment::from_pool(),
    ));
    let zero = s
        .find_on_battlefield(P0, &ZERO_INCORPOREAL_SENSATE)
        .unwrap();
    assert!(s.has_keyword(zero, Keyword::Lifelink));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "nonland"
    );
    let s = choose(&s, P0, vec![bolt]);
    let bolt = exiled_card(&s, P1, &LIGHTNING_BOLT);
    // On their turn they may cast it from exile, for {2} more.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let mut one = s.clone();
    one.player_mut(P1).mana_pool.add(ManaType::Red, 1);
    assert!(
        cast_from(
            &one,
            P1,
            bolt,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "costs {{2}} more"
    );
    let mut three = s.clone();
    three.player_mut(P1).mana_pool.add(ManaType::Red, 3);
    let t = resolve_top(
        &cast_from(
            &three,
            P1,
            bolt,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(t.player(P0).life, 17);
}

/// Zero: "You may exile" - declining leaves the hand alone.
#[test]
fn zero_may_decline_to_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .hand(P0, &[ZERO_INCORPOREAL_SENSATE])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZERO_INCORPOREAL_SENSATE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.exile.is_empty());
}

/// Runs All Good Things... from casting it (chapter I) through chapter IV,
/// exiling `exiles` (one per chapter I-III) from the hand; returns the life
/// gained at chapter IV. The library is arranged so that each chapter's two
/// draws bring the wanted card (the fillers are Mountains).
fn all_good_things_run(exiles: [OracleId; 3]) -> i32 {
    let [e1, e2, e3] = exiles.clone();
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[ALL_GOOD_THINGS])
        .library(
            P0,
            &[
                e1, MOUNTAIN, MOUNTAIN, e2, MOUNTAIN, MOUNTAIN, e3, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .unknown_library(P1, 30)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &ALL_GOOD_THINGS,
        vec![],
        Payment::from_pool(),
    ));
    s = resolve_top(&s);
    for (n, exile) in exiles.into_iter().enumerate() {
        if n > 0 {
            s = advance_until(&s, |s| {
                s.turn.active_player == P0
                    && s.turn.step == Step::PrecombatMain
                    && !s.stack.is_empty()
            });
            s = resolve_top(&s);
        }
        assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
        let card = s
            .player(P0)
            .hand
            .iter()
            .copied()
            .find(|&c| s.object(c).unwrap().card.oracle_id.as_ref() == Some(&exile))
            .expect("the wanted card was drawn");
        s = choose(&s, P0, vec![card]);
    }
    s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let life = s.player(P0).life;
    let s = resolve_top(&s);
    s.player(P0).life - life
}

/// All Good Things... with three exiled cards: all sharing a type gain 10.
#[test]
fn all_good_things_three_exiles_must_all_share_a_type() {
    assert_eq!(all_good_things_run([FOREST, FOREST, FOREST]), 10);
    assert_eq!(all_good_things_run([FOREST, FOREST, BEAR_CUB]), 0);
    // A multi-type card shares a type with each of the others.
    assert_eq!(
        all_good_things_run([ASSEMBLY_SPECIALIST, BEAR_CUB, SAVANNAH_LIONS]),
        10,
        "all creatures"
    );
    assert_eq!(
        all_good_things_run([ASSEMBLY_SPECIALIST, TRICORDER, BEAR_CUB]),
        0,
        "creature and artifact each cover only two"
    );
}

/// All Good Things... (ruling): with zero or one card exiled the condition
/// holds, and you gain 10.
#[test]
fn all_good_things_gains_life_with_zero_or_one_card_exiled() {
    for (extra_lore, gain) in [(2, 10), (1, 10)] {
        let s = Scenario::new()
            .step(Step::Upkeep)
            .battlefield(P0, &[ALL_GOOD_THINGS])
            .counters(P0, &ALL_GOOD_THINGS, CounterKind::lore(), extra_lore)
            .library(P0, &[FOREST; 30])
            .unknown_library(P1, 30)
            .build();
        let mut s = s;
        loop {
            s = advance_until(&s, |s| {
                s.turn.active_player == P0
                    && s.turn.step == Step::PrecombatMain
                    && !s.stack.is_empty()
            });
            let life = s.player(P0).life;
            s = resolve_top(&s);
            if let Some(Decision::EffectChoice { .. }) = s.pending {
                // Chapter III: exile the first card of the hand.
                let card = s.player(P0).hand[0];
                s = choose(&s, P0, vec![card]);
                continue;
            }
            assert_eq!(s.player(P0).life - life, gain, "chapter IV");
            break;
        }
    }
}

/// Dathon (ruling): the Saga spell was countered with Dathon's trigger on
/// the stack; the trigger still draws and deals 2 damage.
#[test]
fn dathon_triggers_for_a_saga_spell_that_is_countered() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[DATHON_HIS_HEART_OPEN])
        .hand(P0, &[THOSE_OLD_SCIENTISTS, ANNUL])
        .unknown_library(P0, 8)
        .build();
    let c = cast(&s, P0, &THOSE_OLD_SCIENTISTS, vec![], Payment::from_pool());
    assert_eq!(c.stack.len(), 2, "the Saga spell and Dathon's trigger");
    let saga_spell = spell_at(&c, 0);
    let c = cast(&c, P0, &ANNUL, vec![obj(saga_spell)], Payment::from_pool());
    let c = resolve_all(&c);
    assert!(c.find_on_battlefield(P0, &THOSE_OLD_SCIENTISTS).is_none());
    assert_eq!(c.player(P1).life, 18, "2 damage");
    assert_eq!(c.player(P0).hand.len(), 1, "drew a card");
}

/// Dathon: with two kinds of counter on the target, a kind is chosen.
#[test]
fn dathon_asks_which_kind_of_counter_to_add() {
    let quest = CounterKind::Named("quest".into());
    let peace = CounterKind::Named("peace".into());
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[DATHON_HIS_HEART_OPEN, PEACE_IN_OUR_TIME])
        .counters(P0, &PEACE_IN_OUR_TIME, peace.clone(), 2)
        .counters(P0, &PEACE_IN_OUR_TIME, quest.clone(), 3)
        .build();
    let dathon = s.find_on_battlefield(P0, &DATHON_HIS_HEART_OPEN).unwrap();
    let peace_card = s.find_on_battlefield(P0, &PEACE_IN_OUR_TIME).unwrap();
    let i = ability_index(&s, dathon, "another counter");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            dathon,
            i,
            vec![obj(peace_card)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.pending.is_some(), "which kind?");
    let c = option(&c, P0, 0);
    let (a, b) = (
        c.object(peace_card).unwrap().counter(&peace),
        c.object(peace_card).unwrap().counter(&quest),
    );
    assert_eq!(a + b, 6, "one more counter of exactly one kind");
    assert!(a == 3 || b == 4);
}

/// The Inner Light, I: a white creature card is a legal target too ("green
/// or white").
#[test]
fn the_inner_light_returns_a_white_creature_card_too() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[THE_INNER_LIGHT])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .build();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_INNER_LIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(lions)]));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Hit It!: with no land among the top five, all five go to the graveyard
/// without any decision.
#[test]
fn hit_it_mills_five_when_there_is_no_land() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[HIT_IT])
        .library(
            P0,
            &[
                BEAR_CUB,
                SAVANNAH_LIONS,
                BEAR_CUB,
                SAVANNAH_LIONS,
                BEAR_CUB,
                FOREST,
            ],
        )
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &HIT_IT,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).graveyard.len(), 5);
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(
        s.find_on_battlefield(P0, &FOREST).is_none(),
        "the sixth stays"
    );
}

/// Bolts `target` from P0's Mountain.
fn bolt_from_mountain(s: &GameState, target: ObjectId) -> GameState {
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(target)],
        Payment::tap(&[mountain]),
    )
}

/// Worf: the doubling lasts until end of turn only, and the total power is
/// judged as attackers are declared: with the trigger on the stack and the
/// total down to 7, it still doubles.
#[test]
fn worf_doubling_ends_at_cleanup_and_ignores_later_power_drops() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[WORF_HONOR_BOUND_WARRIOR, SERRA_ANGEL, BEAR_CUB, MOUNTAIN],
        )
        .counters(
            P0,
            &WORF_HONOR_BOUND_WARRIOR,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let worf = s
        .find_on_battlefield(P0, &WORF_HONOR_BOUND_WARRIOR)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let a = attack(&s, P0, &[worf], P1);
    assert_eq!(a.stack.len(), 1, "3 + 4 + 2 = 9");
    let a = resolve_all(&bolt_from_mountain(&a, bear));
    assert!(a.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(a.power(worf), Some(6), "total power 7 now; still doubled");
    let next = advance_until(&a, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(next.power(worf), Some(3), "doubling ended at cleanup");
}

/// Kirk: the same judgement at the attack, and the exiled card may be played
/// only this turn.
#[test]
fn kirk_exiles_even_if_power_drops_and_the_card_is_playable_only_this_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[KIRK_COMMANDING_OFFICER, SERRA_ANGEL, BEAR_CUB, MOUNTAIN],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, PLAINS, ISLAND])
        .unknown_library(P1, 5)
        .build();
    let kirk = s.find_on_battlefield(P0, &KIRK_COMMANDING_OFFICER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let a = attack(&s, P0, &[kirk], P1);
    assert_eq!(a.stack.len(), 1, "3 + 4 + 2 = 9");
    let a = resolve_all(&bolt_from_mountain(&a, bear));
    let forest = exiled(&a, &FOREST);
    // Not playable on a later turn.
    let later = advance_until(&a, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    assert!(
        apply(
            &later,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only this turn"
    );
}

/// Zero: its controller isn't the owner, so can't play the card it exiled.
#[test]
fn zero_controller_cannot_play_the_exiled_card() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 3)
        .hand(P0, &[ZERO_INCORPOREAL_SENSATE])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZERO_INCORPOREAL_SENSATE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    let bolt = exiled_card(&s, P1, &LIGHTNING_BOLT);
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err(),
        "only its owner may play it"
    );
}
