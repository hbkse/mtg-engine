//! Behaviour tests for the blue Worldwake (WWK) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Vapor Snare steals a creature; at the beginning of its controller's
/// upkeep it stays only if a land of theirs returns to hand (rules 118.12,
/// 118.3).
fn vapor_snare_at_upkeep(lands: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[VAPOR_SNARE])
        .battlefield(P0, lands)
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VAPOR_SNARE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    // On to P0's next upkeep, with its trigger resolving.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    resolve_top(&advance_until(&s, |s| {
        s.turn.active_player == P0 && !s.stack.is_empty()
    }))
}

#[test]
fn vapor_snare_keeps_the_creature_by_returning_a_land() {
    let s = vapor_snare_at_upkeep(&[ISLAND]);
    let s = option(&s, P0, 0);
    let s = match &s.pending {
        Some(_) => {
            let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
            choose(&s, P0, vec![island])
        }
        None => s,
    };
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &VAPOR_SNARE).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn vapor_snare_without_a_land_is_sacrificed() {
    let s = vapor_snare_at_upkeep(&[]);
    assert!(s.find_on_battlefield(P0, &VAPOR_SNARE).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Calcite Snapper: shroud; landfall may switch power and toughness until end
/// of turn.
#[test]
fn calcite_snapper_switches_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[CALCITE_SNAPPER])
        .hand(P0, &[ISLAND])
        .build();
    let snap = s.find_on_battlefield(P0, &CALCITE_SNAPPER).unwrap();
    assert!(s.has_keyword(snap, Keyword::Shroud));
    assert_eq!((s.power(snap), s.toughness(snap)), (Some(1), Some(4)));
    // Declined: unchanged.
    let t = settle(&play_land(&s, P0, &ISLAND));
    let u = settle(&option(&t, P0, 0));
    assert_eq!((u.power(snap), u.toughness(snap)), (Some(1), Some(4)));
    // Accepted: 4/1.
    let t = settle(&option(&t, P0, 1));
    assert_eq!((t.power(snap), t.toughness(snap)), (Some(4), Some(1)));
}

/// Enclave Elite: multikicker {1}{U}; enters with a +1/+1 counter per kick;
/// islandwalk.
#[test]
fn enclave_elite_grows_per_kick() {
    let s = Scenario::new()
        .hand(P0, &[ENCLAVE_ELITE])
        .mana(P0, ManaType::Blue, 7)
        .build();
    for times in [0u32, 2] {
        let p = Payment {
            additional: vec![AdditionalCost::Kicker { times }],
            ..Payment::from_pool()
        };
        let t = settle(&cast(&s, P0, &ENCLAVE_ELITE, vec![], p));
        let e = t.find_on_battlefield(P0, &ENCLAVE_ELITE).unwrap();
        let n = 2 + times as i32;
        assert_eq!((t.power(e), t.toughness(e)), (Some(n), Some(n)));
        assert!(t.has_keyword(e, Keyword::Islandwalk));
    }
}

/// Goliath Sphinx: an 8/7 flier.
#[test]
fn goliath_sphinx_is_a_big_flier() {
    let s = Scenario::new().battlefield(P0, &[GOLIATH_SPHINX]).build();
    let g = s.find_on_battlefield(P0, &GOLIATH_SPHINX).unwrap();
    assert_eq!((s.power(g), s.toughness(g)), (Some(8), Some(7)));
    assert!(s.has_keyword(g, Keyword::Flying));
}

// ----- Halimar Excavator to Wind Zendikon -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn tap_land(s: &GameState, player: PlayerId, land: &OracleId, mana: ManaType) -> GameState {
    let id = bf(s, player, land);
    activate_for_mana(s, player, id, 0, Payment::default(), mana).unwrap()
}

/// Halimar Excavator: when it or another Ally enters, target player mills X
/// cards, X being the number of Allies you control.
#[test]
fn halimar_excavator_mills_for_each_ally() {
    let s = Scenario::new()
        .hand(P0, &[HALIMAR_EXCAVATOR, STONEWORK_PUMA])
        .library(P1, &[FOREST; 12])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HALIMAR_EXCAVATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 1, "one Ally");
    let s = resolve_top(&cast(&s, P0, &STONEWORK_PUMA, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 3, "two Allies: two more");
}

/// Horizon Drake: flying, protection from lands (a land's ability can't target it).
#[test]
fn horizon_drake_has_protection_from_lands() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HORIZON_DRAKE])
        .hand(P1, &[TEETERING_PEAKS])
        .build();
    let drake = bf(&s, P0, &HORIZON_DRAKE);
    assert!(s.has_keyword(drake, Keyword::Flying));
    let s = play_land(&s, P1, &TEETERING_PEAKS);
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P1,
            targets: vec![Target::Object(drake)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "a land can't target it");
}

/// Jace, the Mind Sculptor: +2 may bottom the top card, 0 is a Brainstorm, −1
/// bounces a creature, −12 exiles a library and shuffles the hand away.
#[test]
fn jace_the_mind_sculptor_uses_all_four_abilities() {
    let jace_game = || {
        Scenario::new()
            .battlefield(P0, &[JACE_THE_MIND_SCULPTOR])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST, SHOCK, SERRA_ANGEL, HILL_GIANT, ISLAND])
            .library(P1, &[HILL_GIANT, FOREST, FOREST])
            .hand(P1, &[SHOCK, SHOCK])
    };
    let s = jace_game().build();
    let jace = bf(&s, P0, &JACE_THE_MIND_SCULPTOR);
    let top = s.player(P1).library[0];
    let i = ability_index(&s, jace, "Look at the top");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = choose(&s, P0, vec![top]);
    assert_eq!(*s.player(P1).library.last().unwrap(), top, "on the bottom");
    assert_eq!(arb_loyalty(&s, jace), 5);

    // 0: draw three, put two back.
    let s = jace_game().build();
    let jace = bf(&s, P0, &JACE_THE_MIND_SCULPTOR);
    let i = ability_index(&s, jace, "Draw three");
    let s = resolve_top(&activate(&s, P0, jace, i, vec![], Payment::default()).unwrap());
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 3);
    let s = choose(&s, P0, hand[..2].to_vec());
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards),
        _ => s,
    };
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 4);

    // −1: bounce.
    let s = jace_game().build();
    let jace = bf(&s, P0, &JACE_THE_MIND_SCULPTOR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, jace, "Return target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());

    // −12.
    let s = jace_game()
        .counters(P0, &JACE_THE_MIND_SCULPTOR, CounterKind::Loyalty, 9)
        .build();
    let jace = bf(&s, P0, &JACE_THE_MIND_SCULPTOR);
    let i = ability_index(&s, jace, "Exile all cards");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.exile.len() >= 3, "the library was exiled");
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).library.len(), 2, "the hand shuffled in");
}

fn arb_loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

/// Jwari Shapeshifter: enters as a copy of any Ally creature.
#[test]
fn jwari_shapeshifter_copies_an_ally() {
    let s = Scenario::new()
        .battlefield(P0, &[STONEWORK_PUMA, GRIZZLY_BEARS])
        .hand(P0, &[JWARI_SHAPESHIFTER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let puma = bf(&s, P0, &STONEWORK_PUMA);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &JWARI_SHAPESHIFTER,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterAsCopy { candidates, .. }) = s.pending.clone() else {
        panic!("expected the copy choice, got {:?}", s.pending);
    };
    assert!(candidates.contains(&puma));
    assert!(!candidates.contains(&bears), "not an Ally");
    let s = choose(&s, P0, vec![puma]);
    let copy = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Stonework Puma" && o.id != puma)
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(2), Some(2)));
}

/// Mysteries of the Deep: draw two, or three if a land entered under your
/// control this turn (checked as it resolves).
#[test]
fn mysteries_of_the_deep_draws_more_after_a_land() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[MYSTERIES_OF_THE_DEEP, FOREST])
            .library(P0, &[SHOCK; 6])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let s = setup();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYSTERIES_OF_THE_DEEP,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3, "Forest and two cards");
    let s = setup();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYSTERIES_OF_THE_DEEP,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3, "three cards");
}

/// Permafrost Trap: {U} if an opponent had a green creature enter this turn;
/// taps up to two creatures, which stay tapped through their next untap step.
#[test]
fn permafrost_trap_freezes_two_creatures() {
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let setup = |green: bool| {
        let mut sc = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[ISLAND])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
            .hand(P0, &[PERMAFROST_TRAP])
            .library(P0, &[FOREST; 8])
            .library(P1, &[FOREST; 8]);
        if green {
            sc = sc.hand(P1, &[GRIZZLY_BEARS]).mana(P1, ManaType::Green, 2);
        }
        sc.build()
    };
    let s = setup(true);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = act(&s, GameAction::pass(P1));
    let s = tap_land(&s, P0, &ISLAND, ManaType::Blue);
    let id = s.find_in_hand(P0, &PERMAFROST_TRAP).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            id,
            vec![Target::Object(giant), Target::Object(angel)],
            alt.clone(),
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().tapped && s.object(angel).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Draw);
    assert!(
        s.object(giant).unwrap().tapped,
        "stays tapped on P1's next untap"
    );

    // No green creature: the alternative cost isn't available.
    let s = setup(false);
    let s = act(&s, GameAction::pass(P1));
    let s = tap_land(&s, P0, &ISLAND, ManaType::Blue);
    let id = s.find_in_hand(P0, &PERMAFROST_TRAP).unwrap();
    assert!(cast_from(&s, P0, id, vec![], alt).is_err());
}

/// Quest for Ula's Temple: a quest counter (optional) when the top card is a
/// creature at your upkeep; with three, a sea monster comes from hand at an end step.
#[test]
fn quest_for_ulas_temple_counts_creatures_and_cheats_serpents() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[QUEST_FOR_ULAS_TEMPLE])
        .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
        .library(P1, &[FOREST; 4])
        .build();
    let quest = bf(&s, P0, &QUEST_FOR_ULAS_TEMPLE);
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = resolve_top(&s);
    // They may look, then may reveal the creature card they see (ruling).
    let s = option(&s, P0, 1);
    let top = s.player(P0).library[0];
    assert!(s.visible_to(top, P0) && !s.visible_to(top, P1));
    let s = option(&s, P0, 1);
    assert!(s.knows(top, P1));
    assert_eq!(
        s.object(quest)
            .unwrap()
            .counters
            .get(&CounterKind::Named("quest".into()))
            .copied(),
        Some(1)
    );

    // A noncreature top card: nothing to decide.
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[QUEST_FOR_ULAS_TEMPLE])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .library(P1, &[FOREST; 4])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.pending.is_none());
    let top = s.player(P0).library[0];
    assert!(s.knows(top, P0) && !s.knows(top, P1), "it stays hidden");

    // Three counters: at an end step put a Serpent from hand onto the battlefield.
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_ULAS_TEMPLE])
        .counters(
            P0,
            &QUEST_FOR_ULAS_TEMPLE,
            CounterKind::Named("quest".into()),
            3,
        )
        .hand(P0, &[SHOAL_SERPENT, GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let serpent = s.find_in_hand(P0, &SHOAL_SERPENT).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(candidates, vec![serpent]);
    assert!(!candidates.contains(&bears));
    let s = choose(&s, P0, vec![serpent]);
    assert!(s.find_on_battlefield(P0, &SHOAL_SERPENT).is_some());
}

/// Sejiri Merfolk: first strike and lifelink while you control a Plains.
#[test]
fn sejiri_merfolk_needs_a_plains() {
    let s = Scenario::new().battlefield(P0, &[SEJIRI_MERFOLK]).build();
    let id = bf(&s, P0, &SEJIRI_MERFOLK);
    assert!(!s.has_keyword(id, Keyword::FirstStrike));
    let s = Scenario::new()
        .battlefield(P0, &[SEJIRI_MERFOLK, PLAINS])
        .build();
    let id = bf(&s, P0, &SEJIRI_MERFOLK);
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    assert!(s.has_keyword(id, Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[SEJIRI_MERFOLK])
        .battlefield(P1, &[PLAINS])
        .build();
    let id = bf(&s, P0, &SEJIRI_MERFOLK);
    assert!(
        !s.has_keyword(id, Keyword::Lifelink),
        "an opponent's Plains"
    );
}

/// Selective Memory: search for any number of nonland cards and exile them.
#[test]
fn selective_memory_exiles_any_number_of_nonland_cards() {
    let s = Scenario::new()
        .hand(P0, &[SELECTIVE_MEMORY])
        .library(P0, &[GRIZZLY_BEARS, FOREST, SHOCK, HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SELECTIVE_MEMORY,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert!(!candidates.contains(&forest));
    let s = choose(&s, P0, vec![bears, shock]);
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Spell Contortion: counter unless its controller pays {2}; draw a card for
/// each kick, whether or not they pay.
#[test]
fn spell_contortion_draws_for_each_kick() {
    for (pays, countered) in [(false, true), (true, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SPELL_CONTORTION])
            .library(P0, &[FOREST; 6])
            .mana(P1, ManaType::Green, 2)
            .mana(P1, ManaType::Colorless, 2)
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let bears = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &SPELL_CONTORTION,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Kicker { times: 2 }],
                ..Payment::from_pool()
            },
        );
        let s = resolve_top(&s);
        let s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => pay(&s, player, pays.then(Payment::from_pool)),
            other => panic!("expected the payment, got {other:?}"),
        };
        assert_eq!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(), countered);
        assert_eq!(s.player(P0).hand.len(), 2, "two kicks, two cards");
    }
}

/// Surrakar Banisher: when it enters, you may return target tapped creature.
#[test]
fn surrakar_banisher_bounces_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SURRAKAR_BANISHER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SURRAKAR_BANISHER,
        vec![],
        Payment::from_pool(),
    ));
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bears)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "untapped");
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Thada Adel: islandwalk; combat damage exiles an artifact from the damaged
/// player's library and lets you play it this turn.
#[test]
fn thada_adel_steals_an_artifact_to_play() {
    let s = Scenario::new()
        .battlefield(P0, &[THADA_ADEL_ACQUISITOR, FOREST])
        .battlefield(P1, &[ISLAND, GRIZZLY_BEARS])
        .library(P1, &[FOREST, SOL_RING, FOREST])
        .library(P0, &[FOREST; 4])
        .build();
    let thada = bf(&s, P0, &THADA_ADEL_ACQUISITOR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let ring = find_in_library(&s, P1, &SOL_RING).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[thada], P1);
    let s = to_declare_blockers(&s);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: thada,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "islandwalk");
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![ring]);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Sol Ring")
    );
    // Play it this turn from exile.
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = tap_land(&s, P0, &FOREST, ManaType::Green);
    let exiled = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Sol Ring")
        .unwrap();
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Tideforce Elemental: {U}, {T}: tap or untap another target creature; landfall
/// may untap it.
#[test]
fn tideforce_elemental_taps_untaps_and_refreshes() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDEFORCE_ELEMENTAL])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let elemental = bf(&s, P0, &TIDEFORCE_ELEMENTAL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, elemental, "tap or untap");
    assert!(
        activate(
            &s,
            P0,
            elemental,
            i,
            vec![Target::Object(elemental)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            elemental,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    assert!(!s.object(bears).unwrap().tapped, "untapped");

    let s = Scenario::new()
        .battlefield_tapped(P0, &[TIDEFORCE_ELEMENTAL])
        .hand(P0, &[FOREST])
        .build();
    let elemental = bf(&s, P0, &TIDEFORCE_ELEMENTAL);
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(!s.object(elemental).unwrap().tapped);
}

/// Treasure Hunt: reveal until a nonland card; all the revealed cards go to hand.
#[test]
fn treasure_hunt_takes_the_lands_too() {
    let s = Scenario::new()
        .hand(P0, &[TREASURE_HUNT])
        .library(P0, &[FOREST, ISLAND, SHOCK, HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &TREASURE_HUNT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);
    // All lands: they all come.
    let s = Scenario::new()
        .hand(P0, &[TREASURE_HUNT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &TREASURE_HUNT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Voyager Drake: flying; when it enters, up to X target creatures gain flying,
/// X being the times it was kicked.
#[test]
fn voyager_drake_shares_flying_per_kick() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES])
        .hand(P0, &[VOYAGER_DRAKE])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOYAGER_DRAKE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 2 }],
            ..Payment::from_pool()
        },
    ));
    let too_many = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![
                Target::Object(bears),
                Target::Object(giant),
                Target::Object(elves),
            ],
        },
        &ApplyFlags::NONE,
    );
    assert!(too_many.is_err(), "only two kicks");
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(giant)]);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(giant, Keyword::Flying));
    assert!(!s.has_keyword(elves, Keyword::Flying));

    // Unkicked: no targets at all.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VOYAGER_DRAKE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &VOYAGER_DRAKE, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![])
    } else {
        s
    };
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Flying));
}

/// Wind Zendikon: the land becomes a 2/2 blue flying Elemental creature; when
/// it dies, the land card returns to its owner's hand.
#[test]
fn wind_zendikon_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[WIND_ZENDIKON])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WIND_ZENDIKON,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(2), Some(2)));
    assert!(s.has_keyword(forest, Keyword::Flying));
    let c = s.characteristics(forest).unwrap();
    assert!(c.types.contains(&CardType::Land) && c.types.contains(&CardType::Creature));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "returned to hand");
}

/// Jwari Shapeshifter: the copy is optional; declining leaves a 0/0 that dies.
#[test]
fn jwari_shapeshifter_may_decline_to_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[STONEWORK_PUMA])
        .hand(P0, &[JWARI_SHAPESHIFTER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JWARI_SHAPESHIFTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &JWARI_SHAPESHIFTER).is_none());
    assert!(
        s.find_in_graveyard(P0, &JWARI_SHAPESHIFTER).is_some(),
        "a 0/0 dies"
    );
}

/// Jace's −12 against a player with no cards in hand: the library is exiled and
/// nothing is shuffled in.
#[test]
fn jace_minus_twelve_with_an_empty_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_THE_MIND_SCULPTOR])
        .counters(P0, &JACE_THE_MIND_SCULPTOR, CounterKind::Loyalty, 9)
        .library(P1, &[FOREST; 5])
        .build();
    let jace = bf(&s, P0, &JACE_THE_MIND_SCULPTOR);
    let i = ability_index(&s, jace, "Exile all cards");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.player(P1).library.is_empty());
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.exile.len(), 5);
}

/// Quest for Ula's Temple: revealing the creature and adding the counter is a
/// choice you can decline.
#[test]
fn quest_for_ulas_temple_reveal_is_optional() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[QUEST_FOR_ULAS_TEMPLE])
        .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
        .library(P1, &[FOREST; 4])
        .build();
    let quest = bf(&s, P0, &QUEST_FOR_ULAS_TEMPLE);
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.object(quest).unwrap().counters.is_empty());
}

/// Calcite Snapper: two landfalls in one turn (a land played, then Harrow's
/// two lands), each accepted, switch the P/T back and forth; three switches
/// in all leave it 4/1.
#[test]
fn calcite_snapper_switches_twice() {
    let s = Scenario::new()
        .battlefield(P0, &[CALCITE_SNAPPER, FOREST])
        .hand(P0, &[ISLAND, HARROW])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let snap = s.find_on_battlefield(P0, &CALCITE_SNAPPER).unwrap();
    let t = settle(&play_land(&s, P0, &ISLAND));
    let t = settle(&option(&t, P0, 1));
    assert_eq!((t.power(snap), t.toughness(snap)), (Some(4), Some(1)));
    // Harrow: sacrifice a land as an additional cost, fetch two Forests.
    let forest = t.find_on_battlefield(P0, &FOREST).unwrap();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Sacrifice(forest)];
    let t = cast(&t, P0, &HARROW, vec![], p);
    let t = settle(&t);
    let mut t = t;
    for _ in 0..6 {
        t = match t.pending.clone() {
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                player,
                ..
            }) => settle(&option(&t, player, 1)),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                player,
                ..
            }) => settle(&choose(&t, player, candidates[..2].to_vec())),
            _ => break,
        };
    }
    // Two lands entered: two more switches (4/1 -> 1/4 -> 4/1), one landfall
    // trigger per land.
    assert_eq!((t.power(snap), t.toughness(snap)), (Some(4), Some(1)));
}
