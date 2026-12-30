//! Behaviour tests for the blue Phyrexia: All Will Be One (ONE) cards, each
//! checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn oil_counter() -> CounterKind {
    CounterKind::Named("oil".into())
}

fn oil_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&oil_counter())
}

fn is_artifact(s: &GameState, id: ObjectId) -> bool {
    s.characteristics(id)
        .is_some_and(|c| c.has_type(CardType::Artifact))
}

/// Whether `player`'s `id` has toxic (total toxic value of at least 1).
fn has_toxic(s: &GameState, player: PlayerId, id: ObjectId) -> bool {
    s.objects_matching(&ObjectFilter::creature().with_toxic(), player, None)
        .contains(&id)
}

/// Whether the action is refused.
fn refused(s: &GameState, action: GameAction) -> bool {
    apply(s, action, &ApplyFlags::NONE).is_err()
}

/// Whether a "you may" is waiting for an answer.
fn is_optional(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    )
}

/// Answers a pending proliferate choosing `targets`; with none to choose
/// the engine may not ask at all.
fn proliferate_choosing(s: &GameState, targets: Vec<Target>) -> GameState {
    match s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Proliferate { .. },
            ..
        }) => choose_targets(s, P0, targets),
        _ => s.clone(),
    }
}

/// Aspirant's Ascent: +1/+3, flying and toxic 1 until end of turn, on a
/// creature only; the poison comes with the combat damage.
#[test]
fn aspirants_ascent_gives_plus_one_plus_three_flying_and_toxic() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ASPIRANTS_ASCENT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ASPIRANTS_ASCENT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "creatures only"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASPIRANTS_ASCENT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.toughness(bears), Some(5));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(has_toxic(&s, P0, bears));
    let s = hit_unblocked(&s, bears);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P1).poison(), 1);
}

/// Atmosphere Surgeon: a noncreature spell puts an oil counter on it, a
/// creature spell doesn't; removing one gives target creature flying, at
/// sorcery speed only.
#[test]
fn atmosphere_surgeon_counts_noncreature_spells_and_grants_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[ATMOSPHERE_SURGEON, GRIZZLY_BEARS])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let surgeon = s.find_on_battlefield(P0, &ATMOSPHERE_SURGEON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a creature spell doesn't trigger it");
    let s = resolve_top(&s);
    assert_eq!(oil_on(&s, surgeon), 0);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(oil_on(&s, surgeon), 1);
    let index = ability_index(&s, surgeon, "Remove an oil counter");
    let s = activate(
        &s,
        P0,
        surgeon,
        index,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(oil_on(&s, surgeon), 0, "removed as a cost");
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(
        activate(
            &s,
            P0,
            surgeon,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "no counter left"
    );

    // Not in combat, even with a counter.
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[ATMOSPHERE_SURGEON, GRIZZLY_BEARS])
        .counters(P0, &ATMOSPHERE_SURGEON, oil_counter(), 1)
        .build();
    let surgeon = s.find_on_battlefield(P0, &ATMOSPHERE_SURGEON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        activate(
            &s,
            P0,
            surgeon,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "sorcery speed"
    );
}

/// Blue Sun's Twilight: gains control of a creature with mana value X or
/// less; with X of 5 or more also a token copy.
#[test]
fn blue_suns_twilight_steals_and_copies_with_x_five() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[BLUE_SUNS_TWILIGHT])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &BLUE_SUNS_TWILIGHT).unwrap();
    let try_x = |target: ObjectId, x: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(target)])
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_x(angel, 3).is_err(), "Serra Angel's mana value is 5");
    let after = resolve_top(&try_x(bears, 3).unwrap());
    assert_eq!(after.object(bears).unwrap().controller, P0);
    assert_eq!(
        after
            .objects_matching(&ObjectFilter::creature().you_control(), P0, None)
            .len(),
        1,
        "no copy below X = 5"
    );
    let after = resolve_top(&try_x(angel, 5).unwrap());
    assert_eq!(after.object(angel).unwrap().controller, P0);
    let angels = after
        .objects_matching(&ObjectFilter::creature().you_control(), P0, None)
        .into_iter()
        .filter(|id| after.object(*id).unwrap().card.name == "Serra Angel")
        .count();
    assert_eq!(angels, 2, "the stolen one and a token copy");
}

/// Chrome Prowler: flash; when it enters, taps target creature an opponent
/// controls.
#[test]
fn chrome_prowler_taps_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GIANT_SPIDER])
        .hand(P0, &[CHROME_PROWLER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let s = resolve_top(&cast(&s, P0, &CHROME_PROWLER, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        refused(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)],
            }
        ),
        "an opponent's creature only"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(spider)]));
    assert!(s.object(spider).unwrap().tapped);
    assert!(!s.object(mine).unwrap().tapped);
}

/// Distorted Curiosity: costs {2} less while an opponent has three or more
/// poison counters.
#[test]
fn distorted_curiosity_costs_two_less_when_corrupted() {
    let mut s = Scenario::new()
        .hand(P0, &[DISTORTED_CURIOSITY])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    assert!(
        try_cast(&s, P0, &DISTORTED_CURIOSITY, vec![], Payment::from_pool()).is_err(),
        "{{U}} isn't enough yet"
    );
    s.player_mut(P1).set_poison(2);
    assert!(try_cast(&s, P0, &DISTORTED_CURIOSITY, vec![], Payment::from_pool()).is_err());
    s.player_mut(P1).set_poison(3);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISTORTED_CURIOSITY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2, "draws two cards");
}

/// Encroaching Mycosynth: your nonland permanents, and nonland permanent
/// cards you own elsewhere, are artifacts too; lands and an opponent's
/// permanents aren't.
#[test]
fn encroaching_mycosynth_makes_your_nonland_permanents_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[ENCROACHING_MYCOSYNTH, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SERRA_ANGEL, LIGHTNING_BOLT, DRYAD_ARBOR])
        .graveyard(P0, &[GIANT_SPIDER])
        .build();
    let id = |p: PlayerId, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    assert!(is_artifact(&s, id(P0, &GRIZZLY_BEARS)));
    assert!(is_artifact(&s, id(P0, &ENCROACHING_MYCOSYNTH)));
    assert!(!is_artifact(&s, id(P0, &FOREST)), "lands aren't");
    assert!(!is_artifact(&s, id(P1, &BEAR_CUB)), "not yours");
    assert!(is_artifact(&s, s.find_in_hand(P0, &SERRA_ANGEL).unwrap()));
    assert!(
        !is_artifact(&s, s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap()),
        "an instant isn't a permanent card"
    );
    assert!(
        !is_artifact(&s, s.find_in_hand(P0, &DRYAD_ARBOR).unwrap()),
        "a land creature card isn't a nonland permanent card"
    );
    assert!(is_artifact(
        &s,
        s.find_in_graveyard(P0, &GIANT_SPIDER).unwrap()
    ));
}

/// Escaped Experiment: when it attacks, target creature an opponent
/// controls gets -X/-0, X the number of artifacts you control.
#[test]
fn escaped_experiment_shrinks_by_the_number_of_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[ESCAPED_EXPERIMENT, CHROME_PROWLER])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let experiment = s.find_on_battlefield(P0, &ESCAPED_EXPERIMENT).unwrap();
    let prowler = s.find_on_battlefield(P0, &CHROME_PROWLER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[experiment], P1);
    assert!(
        refused(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(prowler)],
            }
        ),
        "an opponent's creature only"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(s.power(angel), Some(2), "4 - 2 artifacts");
    assert_eq!(s.toughness(angel), Some(4));
}

/// Experimental Augury: one of the top three to hand, the rest on the
/// bottom, then proliferate.
#[test]
fn experimental_augury_takes_one_and_proliferates() {
    let mut s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[EXPERIMENTAL_AUGURY])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    s.player_mut(P1).set_poison(1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPERIMENTAL_AUGURY,
        vec![],
        Payment::from_pool(),
    ));
    let forest = s.player(P0).library[1];
    let s = choose(&s, P0, vec![forest]);
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards.clone()),
        _ => s,
    };
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = proliferate_choosing(&s, vec![Target::Object(bears), Target::Player(P1)]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Swamp",
        "the fourth card is still on top; the other two went below it"
    );
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(s.player(P1).poison(), 2);
}

/// Eye of Malcator: when it enters, scry 2.
#[test]
fn eye_of_malcator_scries_two_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[EYE_OF_MALCATOR])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &EYE_OF_MALCATOR,
        vec![],
        Payment::from_pool(),
    )));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Eye of Malcator: another artifact you control entering makes it a 4/4
/// Phyrexian Eye artifact creature until end of turn; a nonartifact
/// doesn't.
#[test]
fn eye_of_malcator_becomes_a_creature_when_another_artifact_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[EYE_OF_MALCATOR])
        .hand(P0, &[GRIZZLY_BEARS, DROSS_SKULLBOMB])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let eye = s.find_on_battlefield(P0, &EYE_OF_MALCATOR).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "a creature that isn't an artifact");
    assert_eq!(s.power(eye), None);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DROSS_SKULLBOMB,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let c = s.characteristics(eye).unwrap();
    assert!(c.has_type(CardType::Creature) && c.has_type(CardType::Artifact));
    assert!(c.has_subtype("Eye"));
    assert_eq!(s.power(eye), Some(4));
    assert_eq!(s.toughness(eye), Some(4));
    // Until end of turn: at the next turn it's an artifact again.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.power(eye), None);
}

/// Eye of Malcator, rule 205.1b: "becomes a 4/4 Phyrexian Eye artifact
/// creature" keeps its other card types — here the land type Toph, the
/// First Metalbender gives it.
#[test]
fn eye_of_malcator_keeps_its_other_types_as_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TOPH_THE_FIRST_METALBENDER, EYE_OF_MALCATOR])
        .hand(P0, &[DROSS_SKULLBOMB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let eye = s.find_on_battlefield(P0, &EYE_OF_MALCATOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DROSS_SKULLBOMB,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let c = s.characteristics(eye).unwrap();
    assert!(c.has_type(CardType::Creature) && c.has_type(CardType::Artifact));
    assert!(c.has_type(CardType::Land), "still a land");
    assert!(c.has_subtype("Phyrexian") && c.has_subtype("Eye"));
    assert_eq!(s.power(eye), Some(4));
}

/// Font of Progress: enters with two oil counters; "{3}, {T}: Target player
/// mills X cards, where X is the number of oil counters on this artifact."
#[test]
fn font_of_progress_mills_by_its_oil_counters() {
    let s = Scenario::new()
        .hand(P0, &[FONT_OF_PROGRESS])
        .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FONT_OF_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    let font = s.find_on_battlefield(P0, &FONT_OF_PROGRESS).unwrap();
    assert_eq!(oil_on(&s, font), 2);
    let index = ability_index(&s, font, "mills X cards");
    let s = activate(
        &s,
        P0,
        font,
        index,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Gitaxian Anatomist: "you may tap it. If you do, proliferate": both
/// answers.
#[test]
fn gitaxian_anatomist_may_tap_itself_to_proliferate() {
    let start = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[GITAXIAN_ANATOMIST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = start.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let entered = resolve_top(&resolve_top(&cast(
        &start,
        P0,
        &GITAXIAN_ANATOMIST,
        vec![],
        Payment::from_pool(),
    )));
    let anatomist = entered
        .find_on_battlefield(P0, &GITAXIAN_ANATOMIST)
        .unwrap();
    // Yes.
    let s = option(&entered, P0, 1);
    let s = proliferate_choosing(&s, vec![Target::Object(bears)]);
    assert!(s.object(anatomist).unwrap().tapped);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    // No.
    let s = option(&entered, P0, 0);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(!s.object(anatomist).unwrap().tapped);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Gitaxian Raptor: enters with three oil counters; each removed gives +1/-1
/// until end of turn.
#[test]
fn gitaxian_raptor_trades_toughness_for_power_with_oil() {
    let s = Scenario::new()
        .hand(P0, &[GITAXIAN_RAPTOR])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GITAXIAN_RAPTOR,
        vec![],
        Payment::from_pool(),
    ));
    let raptor = s.find_on_battlefield(P0, &GITAXIAN_RAPTOR).unwrap();
    assert_eq!(oil_on(&s, raptor), 3);
    let index = ability_index(&s, raptor, "+1/-1");
    let mut s = s;
    for _ in 0..2 {
        s = resolve_top(&activate(&s, P0, raptor, index, vec![], Payment::from_pool()).unwrap());
    }
    assert_eq!(oil_on(&s, raptor), 1);
    assert_eq!(s.power(raptor), Some(3));
    assert_eq!(s.toughness(raptor), Some(2));
    // No counters: no activation.
    let none = Scenario::new().battlefield(P0, &[GITAXIAN_RAPTOR]).build();
    let raptor = none.find_on_battlefield(P0, &GITAXIAN_RAPTOR).unwrap();
    assert!(activate(&none, P0, raptor, index, vec![], Payment::from_pool()).is_err());
}

/// Glistener Seer: enters with three oil counters; "{T}, Remove an oil
/// counter from this creature: Scry 1."
#[test]
fn glistener_seer_scries_by_removing_oil() {
    let s = Scenario::new()
        .hand(P0, &[GLISTENER_SEER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &GLISTENER_SEER, vec![], Payment::from_pool()));
    let seer = s.find_on_battlefield(P0, &GLISTENER_SEER).unwrap();
    assert_eq!(oil_on(&s, seer), 3);

    let s = Scenario::new()
        .battlefield(P0, &[GLISTENER_SEER])
        .counters(P0, &GLISTENER_SEER, oil_counter(), 3)
        .library(P0, &[ISLAND, FOREST])
        .build();
    let seer = s.find_on_battlefield(P0, &GLISTENER_SEER).unwrap();
    let index = ability_index(&s, seer, "Scry 1");
    let s = resolve_top(&activate(&s, P0, seer, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(oil_on(&s, seer), 2);
    assert!(s.object(seer).unwrap().tapped);
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Ichor Synthesizer: noncreature spells add oil counters; with four or
/// more it gets +2/+0 and can't be blocked.
#[test]
fn ichor_synthesizer_with_four_oil_counters_is_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[ICHOR_SYNTHESIZER])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &ICHOR_SYNTHESIZER, oil_counter(), 3)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let synth = s.find_on_battlefield(P0, &ICHOR_SYNTHESIZER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(synth), Some(1), "three counters: nothing yet");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(oil_on(&s, synth), 4);
    assert_eq!(s.power(synth), Some(3));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[synth], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        refused(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: cub,
                    attacker: synth,
                }]
            )
            .build()
        ),
        "can't be blocked"
    );
}

/// Malcator's Watcher: when it dies, draw a card.
#[test]
fn malcators_watcher_draws_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[MALCATORS_WATCHER])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let watcher = s.find_on_battlefield(P0, &MALCATORS_WATCHER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(watcher)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &MALCATORS_WATCHER).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Meldweb Curator: puts up to one instant or sorcery card from your
/// graveyard on top of your library, not a creature card.
#[test]
fn meldweb_curator_puts_a_spell_on_top_of_the_library() {
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .library(P0, &[ISLAND])
        .hand(P0, &[MELDWEB_CURATOR])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MELDWEB_CURATOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        refused(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)],
            }
        ),
        "an instant or sorcery card"
    );
    let _ = bolt;
    let after = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
    assert!(after.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    let top = after.player(P0).library[0];
    assert_eq!(after.object(top).unwrap().card.name, "Lightning Bolt");
    // Up to one: none is fine.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Mirrex: "{T}: Add {C}."; any color only the turn it entered; "{3}, {T}:
/// Create a Phyrexian Mite."
#[test]
fn mirrex_makes_any_color_only_the_turn_it_enters() {
    let s = Scenario::new().hand(P0, &[MIRREX]).build();
    let s = play_land(&s, P0, &MIRREX);
    let land = s.find_on_battlefield(P0, &MIRREX).unwrap();
    let after = activate_for_mana(&s, P0, land, 1, Payment::from_pool(), ManaType::Red).unwrap();
    assert!(after.object(land).unwrap().tapped);
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Red), 1);

    // Entered on an earlier turn: no.
    let old = Scenario::new().battlefield(P0, &[MIRREX]).build();
    let land = old.find_on_battlefield(P0, &MIRREX).unwrap();
    assert!(activate_for_mana(&old, P0, land, 1, Payment::from_pool(), ManaType::Red).is_err());
    let colorless = activate(&old, P0, land, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(colorless.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

#[test]
fn mirrex_creates_a_phyrexian_mite() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRREX])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let land = s.find_on_battlefield(P0, &MIRREX).unwrap();
    let index = ability_index(&s, land, "Create a 1/1 colorless Phyrexian Mite");
    let s = resolve_top(&activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap());
    let mite = s
        .find_on_battlefield_named(P0, "Phyrexian Mite Token")
        .unwrap();
    assert!(has_toxic(&s, P0, mite));
    assert_eq!(s.power(mite), Some(1));
}

/// The Monumental Facade: enters with two oil counters; removes one to put
/// an oil counter on an artifact or creature you control, at sorcery speed.
#[test]
fn the_monumental_facade_moves_oil_onto_your_artifact_or_creature() {
    let s = Scenario::new().hand(P0, &[THE_MONUMENTAL_FACADE]).build();
    let s = play_land(&s, P0, &THE_MONUMENTAL_FACADE);
    let land = s.find_on_battlefield(P0, &THE_MONUMENTAL_FACADE).unwrap();
    assert_eq!(oil_on(&s, land), 2);

    let s = Scenario::new()
        .battlefield(P0, &[THE_MONUMENTAL_FACADE, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &THE_MONUMENTAL_FACADE, oil_counter(), 2)
        .build();
    let land = s.find_on_battlefield(P0, &THE_MONUMENTAL_FACADE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, land, "Put an oil counter");
    assert!(
        activate(
            &s,
            P0,
            land,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "your own"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            land,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(oil_on(&s, land), 1);
    assert_eq!(oil_on(&s, bears), 1);
}

/// The Mycosynth Gardens: "{X}, {T}: This land becomes a copy of target
/// nontoken artifact you control with mana value X."
#[test]
fn the_mycosynth_gardens_copies_an_artifact_with_that_mana_value() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[THE_MYCOSYNTH_GARDENS, DROSS_SKULLBOMB, CHROME_PROWLER],
        )
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let land = s.find_on_battlefield(P0, &THE_MYCOSYNTH_GARDENS).unwrap();
    let bomb = s.find_on_battlefield(P0, &DROSS_SKULLBOMB).unwrap();
    let prowler = s.find_on_battlefield(P0, &CHROME_PROWLER).unwrap();
    let index = ability_index(&s, land, "becomes a copy");
    assert!(
        activate_x(
            &s,
            P0,
            land,
            index,
            vec![Target::Object(prowler)],
            Payment::from_pool(),
            1
        )
        .is_err(),
        "mana value 3, not 1"
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            land,
            index,
            vec![Target::Object(bomb)],
            Payment::from_pool(),
            1,
        )
        .unwrap(),
    );
    assert_eq!(s.object(land).unwrap().card.name, "Dross Skullbomb");
    assert!(is_artifact(&s, land));
}

/// The Seedcore: its colored mana is for Phyrexian creature spells only;
/// corrupted, it pumps a 1/1 creature.
#[test]
fn the_seedcore_pumps_a_one_one_when_corrupted() {
    let mut s = Scenario::new()
        .battlefield(P0, &[THE_SEEDCORE, MALCATORS_WATCHER, GRIZZLY_BEARS])
        .build();
    let core = s.find_on_battlefield(P0, &THE_SEEDCORE).unwrap();
    let watcher = s.find_on_battlefield(P0, &MALCATORS_WATCHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, core, "Target 1/1 creature");
    assert!(
        activate(
            &s,
            P0,
            core,
            index,
            vec![Target::Object(watcher)],
            Payment::from_pool()
        )
        .is_err(),
        "not corrupted"
    );
    s.player_mut(P1).set_poison(3);
    assert!(
        activate(
            &s,
            P0,
            core,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "a 2/2 isn't a 1/1"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            core,
            index,
            vec![Target::Object(watcher)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(watcher), Some(3));
    assert_eq!(s.toughness(watcher), Some(2));
}

#[test]
fn the_seedcore_colored_mana_only_casts_phyrexian_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SEEDCORE])
        .hand(P0, &[CHROME_PROWLER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let core = s.find_on_battlefield(P0, &THE_SEEDCORE).unwrap();
    let s = activate_for_mana(&s, P0, core, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "not a Phyrexian creature"
    );
    let s = cast(&s, P0, &CHROME_PROWLER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// P0's upkeep of turn 3, with the trigger(s) on the stack.
fn to_upkeep_triggers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    })
}

/// Meldweb Strider: enters with an oil counter; removing it makes it an
/// artifact creature until end of turn.
#[test]
fn meldweb_strider_becomes_a_creature_by_removing_oil() {
    let s = Scenario::new()
        .hand(P0, &[MELDWEB_STRIDER])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MELDWEB_STRIDER,
        vec![],
        Payment::from_pool(),
    ));
    let strider = s.find_on_battlefield(P0, &MELDWEB_STRIDER).unwrap();
    assert_eq!(oil_on(&s, strider), 1);
    assert_eq!(s.power(strider), None, "a noncreature Vehicle");
    let index = ability_index(&s, strider, "Remove an oil counter");
    let s = resolve_top(&activate(&s, P0, strider, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(strider), Some(5));
    assert_eq!(s.toughness(strider), Some(5));
    assert!(
        activate(&s, P0, strider, index, vec![], Payment::from_pool()).is_err(),
        "no counter left"
    );
}

/// Mercurial Spelldancer: can't be blocked; combat damage lets you remove
/// two oil counters to copy the next instant or sorcery you cast this
/// turn.
#[test]
fn mercurial_spelldancer_copies_your_next_spell() {
    let start = Scenario::new()
        .battlefield(P0, &[MERCURIAL_SPELLDANCER, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &MERCURIAL_SPELLDANCER, oil_counter(), 2)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let mountain = start.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let dancer = start
        .find_on_battlefield(P0, &MERCURIAL_SPELLDANCER)
        .unwrap();
    let cub = start.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Unblockable.
    let s = advance_until(&start, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[dancer], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(refused(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: cub,
                attacker: dancer,
            }]
        )
        .build()
    ));
    // Hit it again for the trigger.
    let hit = hit_unblocked(&start, dancer);
    let asked = resolve_top(&hit);
    assert!(is_optional(&asked));
    // Decline: nothing removed.
    let declined = option(&asked, P0, 0);
    assert_eq!(oil_on(&declined, dancer), 2);
    // Accept: two counters removed, the next Bolt is copied.
    let s = option(&asked, P0, 1);
    assert_eq!(oil_on(&s, dancer), 0);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    // The delayed trigger copies it; the copy's new targets are offered.
    let mut s = resolve_top(&s);
    for _ in 0..10 {
        if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        } else if s.stack.is_empty() {
            break;
        } else {
            s = resolve_top(&s);
        }
    }
    assert_eq!(s.player(P1).life, 20 - 2 - 3 - 3, "the Bolt and its copy");
}

/// Mercurial Spelldancer: one oil counter isn't enough to be asked.
#[test]
fn mercurial_spelldancer_needs_two_oil_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[MERCURIAL_SPELLDANCER])
        .counters(P0, &MERCURIAL_SPELLDANCER, oil_counter(), 1)
        .build();
    let dancer = s.find_on_battlefield(P0, &MERCURIAL_SPELLDANCER).unwrap();
    let s = resolve_top(&hit_unblocked(&s, dancer));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(oil_on(&s, dancer), 1);
}

/// Mesmerizing Dose: when it enters, tap enchanted creature then
/// proliferate; the creature doesn't untap.
#[test]
fn mesmerizing_dose_taps_proliferates_and_keeps_it_tapped() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[MESMERIZING_DOSE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MESMERIZING_DOSE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert!(s.object(bears).unwrap().tapped);
    let s = proliferate_choosing(&s, vec![Target::Object(bears)]);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    // Through its controller's untap step.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
}

/// Mindsplice Apparatus: flash; an oil counter each of your upkeeps; instant
/// and sorcery spells you cast cost {1} less for each; not creature spells.
#[test]
fn mindsplice_apparatus_reduces_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[MINDSPLICE_APPARATUS])
        .counters(P0, &MINDSPLICE_APPARATUS, oil_counter(), 2)
        .hand(P0, &[VOLT_CHARGE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let after = cast(
        &s,
        P0,
        &VOLT_CHARGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(
        after.stack.len(),
        1,
        "{{2}}{{R}} for {{R}} with two counters"
    );
    let one = Scenario::new()
        .battlefield(P0, &[MINDSPLICE_APPARATUS])
        .counters(P0, &MINDSPLICE_APPARATUS, oil_counter(), 1)
        .hand(P0, &[VOLT_CHARGE])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(
            &one,
            P0,
            &VOLT_CHARGE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "one counter: {{1}}{{R}}"
    );
    let green = Scenario::new()
        .battlefield(P0, &[MINDSPLICE_APPARATUS])
        .counters(P0, &MINDSPLICE_APPARATUS, oil_counter(), 2)
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(
        try_cast(&green, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "not a creature spell"
    );
}

#[test]
fn mindsplice_apparatus_gains_an_oil_counter_each_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[MINDSPLICE_APPARATUS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let apparatus = s.find_on_battlefield(P0, &MINDSPLICE_APPARATUS).unwrap();
    let s = to_upkeep_triggers(&s);
    let s = resolve_top(&s);
    assert_eq!(oil_on(&s, apparatus), 1);
}

/// Minor Misstep: counters a spell with mana value 1 or less only.
#[test]
fn minor_misstep_counters_mana_value_one_or_less() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, MINOR_MISSTEP, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears_spell = spell_at(&bears, 0);
    assert!(
        try_cast(
            &bears,
            P0,
            &MINOR_MISSTEP,
            vec![Target::Object(bears_spell)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 2"
    );
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt_spell = spell_at(&bolt, 0);
    let s = resolve_top(&cast(
        &bolt,
        P0,
        &MINOR_MISSTEP,
        vec![Target::Object(bolt_spell)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Prologue to Phyresis: each opponent gets a poison counter; draw a card.
#[test]
fn prologue_to_phyresis_poisons_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[PROLOGUE_TO_PHYRESIS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROLOGUE_TO_PHYRESIS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).poison(), 1);
    assert_eq!(s.player(P0).poison(), 0);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Quicksilver Fisher: when it enters, draw a card, then discard a card.
#[test]
fn quicksilver_fisher_loots_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[QUICKSILVER_FISHER, ISLAND])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &QUICKSILVER_FISHER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 2, "drew");
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Reject Imperfection: counters; proliferates only if that spell's mana
/// value was 3 or less.
#[test]
fn reject_imperfection_proliferates_for_cheap_spells() {
    let mut s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, REJECT_IMPERFECTION, GIANT_SPIDER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Green, 1)
        .build();
    s.player_mut(P1).set_poison(1);
    let cheap = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let target = spell_at(&cheap, 0);
    let after = resolve_top(&cast(
        &cheap,
        P0,
        &REJECT_IMPERFECTION,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ));
    assert_eq!(after.player(P1).life, 20, "countered");
    let after = proliferate_choosing(&after, vec![Target::Player(P1)]);
    assert_eq!(after.player(P1).poison(), 2);

    let big = cast(&s, P0, &GIANT_SPIDER, vec![], Payment::from_pool());
    let target = spell_at(&big, 0);
    let after = resolve_top(&cast(
        &big,
        P0,
        &REJECT_IMPERFECTION,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ));
    assert!(after.pending.is_none(), "mana value 4: no proliferate");
    assert_eq!(after.player(P1).poison(), 1);
    assert!(after.find_in_graveyard(P0, &GIANT_SPIDER).is_some());
}

/// Serum Snare: returns a nonland permanent; proliferates if its mana value
/// was 3 or less.
#[test]
fn serum_snare_returns_and_proliferates_for_cheap_permanents() {
    let mut s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .hand(P0, &[SERUM_SNARE, SERUM_SNARE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    s.player_mut(P1).set_poison(1);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SERUM_SNARE,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "nonland only"
    );
    let big = resolve_top(&cast(
        &s,
        P0,
        &SERUM_SNARE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(big.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(big.pending.is_none(), "mana value 5: no proliferate");
    assert_eq!(big.player(P1).poison(), 1);
    let cheap = resolve_top(&cast(
        &s,
        P0,
        &SERUM_SNARE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let cheap = proliferate_choosing(&cheap, vec![Target::Player(P1)]);
    assert!(cheap.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(cheap.player(P1).poison(), 2);
}

/// Tamiyo's Immobilizer: enters with four oil counters; "{T}, Remove an oil
/// counter from this artifact: Tap target artifact or creature."
#[test]
fn tamiyos_immobilizer_taps_an_artifact_or_creature() {
    let s = Scenario::new()
        .hand(P0, &[TAMIYOS_IMMOBILIZER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAMIYOS_IMMOBILIZER,
        vec![],
        Payment::from_pool(),
    ));
    let imm = s.find_on_battlefield(P0, &TAMIYOS_IMMOBILIZER).unwrap();
    assert_eq!(oil_on(&s, imm), 4);

    let s = Scenario::new()
        .battlefield(P0, &[TAMIYOS_IMMOBILIZER])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .counters(P0, &TAMIYOS_IMMOBILIZER, oil_counter(), 4)
        .build();
    let imm = s.find_on_battlefield(P0, &TAMIYOS_IMMOBILIZER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let index = ability_index(&s, imm, "Tap target artifact or creature");
    assert!(
        activate(
            &s,
            P0,
            imm,
            index,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a land is neither"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            imm,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(oil_on(&s, imm), 3);
}

/// Tamiyo's Logbook: "{5}{U}, {T}: Draw a card." costs {1} less for each
/// other artifact you control.
#[test]
fn tamiyos_logbook_costs_less_for_other_artifacts() {
    let build = |others: usize, mana: u32| {
        let mut cards = vec![TAMIYOS_LOGBOOK];
        cards.extend(std::iter::repeat_n(DROSS_SKULLBOMB, others));
        Scenario::new()
            .battlefield(P0, &cards)
            .library(P0, &[ISLAND])
            .mana(P0, ManaType::Blue, mana)
            .build()
    };
    let s = build(2, 4);
    let book = s.find_on_battlefield(P0, &TAMIYOS_LOGBOOK).unwrap();
    let index = ability_index(&s, book, "Draw a card");
    let s = resolve_top(&activate(&s, P0, book, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let s = build(1, 4);
    let book = s.find_on_battlefield(P0, &TAMIYOS_LOGBOOK).unwrap();
    assert!(
        activate(&s, P0, book, index, vec![], Payment::from_pool()).is_err(),
        "one other artifact: {{4}}{{U}}"
    );
}

/// Thrummingbird: combat damage to a player proliferates.
#[test]
fn thrummingbird_proliferates_on_combat_damage() {
    let mut s = Scenario::new().battlefield(P0, &[THRUMMINGBIRD]).build();
    s.player_mut(P1).set_poison(1);
    let bird = s.find_on_battlefield(P0, &THRUMMINGBIRD).unwrap();
    let s = resolve_top(&hit_unblocked(&s, bird));
    let s = proliferate_choosing(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).poison(), 2);
}

/// Transplant Theorist: when it or another artifact you control enters, you
/// may draw a card, then discard a card; "{2}: Put target card from your
/// graveyard on the bottom of your library."
#[test]
fn transplant_theorist_loots_for_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSPLANT_THEORIST])
        .hand(P0, &[DROSS_SKULLBOMB, GRIZZLY_BEARS, ISLAND])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    // A nonartifact creature doesn't trigger it.
    let bears = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(bears.stack.is_empty());
    let entered = resolve_top(&cast(
        &s,
        P0,
        &DROSS_SKULLBOMB,
        vec![],
        Payment::from_pool(),
    ));
    let asked = resolve_top(&entered);
    assert!(is_optional(&asked));
    let declined = option(&asked, P0, 0);
    assert!(declined.find_in_hand(P0, &FOREST).is_none());
    let yes = option(&asked, P0, 1);
    let island = yes.find_in_hand(P0, &ISLAND).unwrap();
    let yes = choose(&yes, P0, vec![island]);
    assert!(yes.find_in_hand(P0, &FOREST).is_some());
    assert!(yes.find_in_graveyard(P0, &ISLAND).is_some());
}

#[test]
fn transplant_theorist_puts_a_graveyard_card_on_the_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSPLANT_THEORIST])
        .graveyard(P0, &[ISLAND])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let theorist = s.find_on_battlefield(P0, &TRANSPLANT_THEORIST).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let index = ability_index(&s, theorist, "bottom of your library");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            theorist,
            index,
            vec![Target::Object(island)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &ISLAND).is_none());
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Island");
}

/// Trawler Drake: enters with an oil counter and gets +1/+1 for each.
#[test]
fn trawler_drake_grows_with_oil() {
    let s = Scenario::new()
        .hand(P0, &[TRAWLER_DRAKE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &TRAWLER_DRAKE, vec![], Payment::from_pool()));
    let drake = s.find_on_battlefield(P0, &TRAWLER_DRAKE).unwrap();
    assert_eq!(s.power(drake), Some(1));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(oil_on(&s, drake), 2);
    assert_eq!(s.power(drake), Some(2));
    assert_eq!(s.toughness(drake), Some(2));
}

/// Unctus: other blue creatures you control loot when they become tapped,
/// other artifact creatures you control get +1/+1.
#[test]
fn unctus_grants_looting_to_blue_creatures_and_pumps_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[UNCTUS_GRAND_METATECT, GITAXIAN_RAPTOR, MALCATORS_WATCHER],
        )
        .battlefield(P1, &[MALCATORS_WATCHER])
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST])
        .build();
    let unctus = s.find_on_battlefield(P0, &UNCTUS_GRAND_METATECT).unwrap();
    let raptor = s.find_on_battlefield(P0, &GITAXIAN_RAPTOR).unwrap();
    let watcher = s.find_on_battlefield(P0, &MALCATORS_WATCHER).unwrap();
    let theirs = s.find_on_battlefield(P1, &MALCATORS_WATCHER).unwrap();
    assert_eq!(s.power(watcher), Some(2), "an artifact creature: +1/+1");
    assert_eq!(s.power(theirs), Some(1), "not yours");
    assert_eq!(s.power(raptor), Some(1), "not an artifact");
    assert_eq!(s.power(unctus), Some(2), "other creatures only");
    // Attacking taps the Raptor: loot.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[raptor], P1);
    let s = resolve_top(&s);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Unctus: "{U/P}: Until end of turn, target creature you control becomes a
/// blue artifact in addition to its other colors and types. Activate only as
/// a sorcery."
#[test]
fn unctus_makes_a_creature_a_blue_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[UNCTUS_GRAND_METATECT, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let unctus = s.find_on_battlefield(P0, &UNCTUS_GRAND_METATECT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, unctus, "becomes a blue artifact");
    assert!(
        activate(
            &s,
            P0,
            unctus,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "your creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            unctus,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.colors.contains(&Color::Green) && c.colors.contains(&Color::Blue));
    assert_eq!(s.power(bears), Some(3), "now an artifact creature: +1/+1");
}

/// Unctus's Retrofitter: toxic 1; an artifact you control becomes a 4/4
/// artifact creature for as long as it remains on the battlefield.
#[test]
fn unctuss_retrofitter_animates_an_artifact_while_it_stays() {
    let s = Scenario::new()
        .battlefield(P0, &[DROSS_SKULLBOMB])
        .hand(P0, &[UNCTUSS_RETROFITTER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bomb = s.find_on_battlefield(P0, &DROSS_SKULLBOMB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNCTUSS_RETROFITTER,
        vec![],
        Payment::from_pool(),
    ));
    let retrofitter = s.find_on_battlefield(P0, &UNCTUSS_RETROFITTER).unwrap();
    assert!(has_toxic(&s, P0, retrofitter));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bomb)]));
    assert_eq!(s.power(bomb), Some(4));
    assert_eq!(s.toughness(bomb), Some(4));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(retrofitter)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &UNCTUSS_RETROFITTER).is_none());
    assert_eq!(s.power(bomb), None, "an artifact again");
}

/// Vivisurgeon's Insight: draw three cards, then proliferate.
#[test]
fn vivisurgeons_insight_draws_three_and_proliferates() {
    let mut s = Scenario::new()
        .hand(P0, &[VIVISURGEONS_INSIGHT])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    s.player_mut(P1).set_poison(2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIVISURGEONS_INSIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    let s = proliferate_choosing(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).poison(), 3);
}

/// Watchful Blisterzoa: enters with an oil counter; when it dies, draw
/// cards equal to the oil counters on it.
#[test]
fn watchful_blisterzoa_draws_for_its_oil_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[WATCHFUL_BLISTERZOA])
        .counters(P0, &WATCHFUL_BLISTERZOA, oil_counter(), 2)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let zoa = s.find_on_battlefield(P0, &WATCHFUL_BLISTERZOA).unwrap();
    let mut s = s;
    for _ in 0..2 {
        s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(zoa)],
            Payment::from_pool(),
        ));
    }
    s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &WATCHFUL_BLISTERZOA).is_some());
    assert_eq!(s.player(P0).hand.len(), 2, "two oil counters: two cards");

    let cast_it = Scenario::new()
        .hand(P0, &[WATCHFUL_BLISTERZOA])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let cast_it = resolve_top(&cast(
        &cast_it,
        P0,
        &WATCHFUL_BLISTERZOA,
        vec![],
        Payment::from_pool(),
    ));
    let zoa = cast_it
        .find_on_battlefield(P0, &WATCHFUL_BLISTERZOA)
        .unwrap();
    assert_eq!(oil_on(&cast_it, zoa), 1);
}

/// Serum Sovereign: noncreature spells add oil counters; "{U}, Remove an
/// oil counter from this creature: Draw a card, then scry 2."
#[test]
fn serum_sovereign_draws_and_scries_by_removing_oil() {
    let s = Scenario::new()
        .battlefield(P0, &[SERUM_SOVEREIGN])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sovereign = s.find_on_battlefield(P0, &SERUM_SOVEREIGN).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert_eq!(oil_on(&s, sovereign), 1);
    let index = ability_index(&s, sovereign, "Draw a card, then scry 2");
    let s = resolve_top(&activate(&s, P0, sovereign, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(oil_on(&s, sovereign), 0);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Argentum Masticore: each upkeep, sacrifice it unless you discard a card;
/// when you do, destroy a nonland permanent an opponent controls with mana
/// value no greater than the discarded card's.
#[test]
fn argentum_masticore_destroys_a_permanent_up_to_the_discards_value() {
    let build = || {
        Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[ARGENTUM_MASTICORE])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .hand(P0, &[LIGHTNING_BOLT, SERRA_ANGEL])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = to_upkeep_triggers(&build());
    let masticore = s.find_on_battlefield(P0, &ARGENTUM_MASTICORE).unwrap();
    let s = resolve_top(&s);
    // Discard the Bolt (mana value 1): neither of their permanents is that
    // cheap, so there's nothing to target.
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let after = discard_for_masticore(&s, bolt);
    assert!(after.find_on_battlefield(P0, &ARGENTUM_MASTICORE).is_some());
    assert!(after.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(after.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    // Discard Serra Angel (mana value 5): either of theirs can be destroyed.
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let after = discard_for_masticore(&s, angel);
    let theirs = after.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let after = resolve_top(&choose_targets(&after, P0, vec![Target::Object(theirs)]));
    assert!(after.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    // Declining the discard sacrifices it.
    let declined = choose(&s, P0, vec![]);
    assert!(
        declined
            .find_on_battlefield(P0, &ARGENTUM_MASTICORE)
            .is_none()
    );
    let _ = masticore;
}

/// Answers Argentum Masticore's "discard a card" cost with `card`.
fn discard_for_masticore(s: &GameState, card: ObjectId) -> GameState {
    choose(s, P0, vec![card])
}

/// Atraxa's Skitterfang: enters with three oil counters; at the beginning
/// of combat you may remove one, and when you do a creature you control
/// gains your choice of a keyword.
#[test]
fn atraxas_skitterfang_grants_a_keyword_by_removing_oil() {
    let s = Scenario::new()
        .hand(P0, &[ATRAXAS_SKITTERFANG])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ATRAXAS_SKITTERFANG,
        vec![],
        Payment::from_pool(),
    ));
    let fang = s.find_on_battlefield(P0, &ATRAXAS_SKITTERFANG).unwrap();
    assert_eq!(oil_on(&s, fang), 3);

    let s = Scenario::new()
        .battlefield(P0, &[ATRAXAS_SKITTERFANG, GRIZZLY_BEARS])
        .counters(P0, &ATRAXAS_SKITTERFANG, oil_counter(), 3)
        .build();
    let fang = s.find_on_battlefield(P0, &ATRAXAS_SKITTERFANG).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let begin = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let asked = resolve_top(&begin);
    assert!(is_optional(&asked));
    // Decline.
    let declined = option(&asked, P0, 0);
    assert_eq!(oil_on(&declined, fang), 3);
    // Accept, target the Bears and choose lifelink (the fourth option).
    let s = option(&asked, P0, 1);
    assert_eq!(oil_on(&s, fang), 2);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 3);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(!s.has_keyword(bears, Keyword::Flying));
}

/// Dune Mover: toxic 1; when it enters, you may search for a basic land,
/// reveal it, then shuffle and put it on top.
#[test]
fn dune_mover_puts_a_basic_land_on_top() {
    let s = Scenario::new()
        .hand(P0, &[DUNE_MOVER])
        .library(P0, &[ISLAND, GRIZZLY_BEARS, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let entered = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DUNE_MOVER,
        vec![],
        Payment::from_pool(),
    )));
    let mover = entered.find_on_battlefield(P0, &DUNE_MOVER).unwrap();
    assert!(has_toxic(&entered, P0, mover));
    assert!(is_optional(&entered));
    let declined = option(&entered, P0, 0);
    assert!(declined.pending.is_none());
    let yes = option(&entered, P0, 1);
    let forest = find_in_library(&yes, P0, &FOREST).unwrap();
    let yes = choose(&yes, P0, vec![forest]);
    let top = yes.player(P0).library[0];
    assert_eq!(yes.object(top).unwrap().card.name, "Forest");
    assert_eq!(yes.player(P0).library.len(), 4, "still in the library");
}

/// Dross Skullbomb: returns a creature card from your graveyard to your hand
/// and draws a card.
#[test]
fn dross_skullbomb_returns_a_creature_card_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[DROSS_SKULLBOMB])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bomb = s.find_on_battlefield(P0, &DROSS_SKULLBOMB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let index = ability_index(&s, bomb, "Return target creature card");
    assert!(
        activate(
            &s,
            P0,
            bomb,
            index,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature card"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bomb,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &DROSS_SKULLBOMB).is_none());
}

/// Surgical Skullbomb: returns a creature to its owner's hand and draws.
#[test]
fn surgical_skullbomb_returns_a_creature_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SURGICAL_SKULLBOMB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bomb = s.find_on_battlefield(P0, &SURGICAL_SKULLBOMB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, bomb, "Return target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bomb,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// P0 casts Lightning Bolt at P1, then Bring the Ending targeting it,
/// which resolves; `poison` is the Bolt's controller's (P0's) poison.
fn bring_the_ending_on_a_bolt(poison: u32) -> GameState {
    let mut s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, BRING_THE_ENDING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    s.player_mut(P0).set_poison(poison);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    resolve_top(&cast(
        &s,
        P0,
        &BRING_THE_ENDING,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ))
}

/// Bring the Ending: counter target spell unless its controller pays {2};
/// paid, the spell resolves.
#[test]
fn bring_the_ending_counters_unless_its_controller_pays() {
    let s = bring_the_ending_on_a_bolt(0);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "the Bolt resolved");
}

/// Bring the Ending: corrupted asks the spell's controller: with three or
/// more poison counters, the spell is countered with no chance to pay.
#[test]
fn bring_the_ending_counters_outright_if_its_controller_is_corrupted() {
    let s = bring_the_ending_on_a_bolt(3);
    assert!(s.pending.is_none(), "no offer to pay");
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Basilica Skullbomb: "{1}, Sacrifice this artifact: Draw a card."
#[test]
fn basilica_skullbomb_sacrifices_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[BASILICA_SKULLBOMB])
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let bomb = s.find_on_battlefield(P0, &BASILICA_SKULLBOMB).unwrap();
    let hand = s.player(P0).hand.len();
    let index = ability_index(&s, bomb, "{1}, Sacrifice this artifact");
    let s = activate(&s, P0, bomb, index, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_on_battlefield(P0, &BASILICA_SKULLBOMB).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Basilica Skullbomb: "{2}{W}, Sacrifice this artifact: Target creature you
/// control gets +2/+2 and gains flying until end of turn. Draw a card.
/// Activate only as a sorcery." Only your own creature, only at sorcery speed.
#[test]
fn basilica_skullbomb_pumps_your_creature_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[BASILICA_SKULLBOMB, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let bomb = s.find_on_battlefield(P0, &BASILICA_SKULLBOMB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, bomb, "Target creature you control");
    assert!(
        activate(
            &s,
            P0,
            bomb,
            index,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "not your creature"
    );
    let hand = s.player(P0).hand.len();
    let s = activate(
        &s,
        P0,
        bomb,
        index,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.toughness(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(s.player(P0).hand.len(), hand + 1);

    // In combat it can't be activated.
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[BASILICA_SKULLBOMB, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bomb = s.find_on_battlefield(P0, &BASILICA_SKULLBOMB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        activate(
            &s,
            P0,
            bomb,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Ichormoon Gauntlet: "Planeswalkers you control have "[0]: Proliferate"
/// and "[−12]: Take an extra turn after this one." Whenever you cast a
/// noncreature spell, choose a counter on target permanent. Put an
/// additional counter of that kind on that permanent."
#[test]
fn ichormoon_gauntlet_gives_planeswalkers_proliferate_and_grows_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[ICHORMOON_GAUNTLET])
        .permanent(P0, test_jace())
        .build();
    let jace = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    let i = ability_index(&s, jace, "0: Proliferate");
    let s = activate(&s, P0, jace, i, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(jace)]);
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 4);
    assert!(ability_index(&s, jace, "Take an extra turn") > 0);

    // The trigger: one kind on the target, no choice.
    let s = Scenario::new()
        .battlefield(P0, &[ICHORMOON_GAUNTLET])
        .permanent(P0, test_jace())
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let jace = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(jace)]));
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 4);
}

/// Ichormoon Gauntlet on a real planeswalker, through the client's path:
/// the granted "[0]: Proliferate" is offered and activatable and
/// proliferates every chosen permanent (rule 701.34a); the cast trigger
/// with two kinds of counter on its target asks which kind (122.6,
/// 608.2d), each labelled.
#[test]
fn ichormoon_gauntlet_on_a_real_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[ICHORMOON_GAUNTLET, JACE_THE_PERFECTED_MIND, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_THE_PERFECTED_MIND).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, jace, "0: Proliferate");
    let offered = queries::abilities(&s, jace, None);
    assert!(offered.iter().any(|a| a.index == i), "offered: {offered:?}");
    assert!(queries::can_activate(&s, P0, jace, i));
    let s = resolve_top(&activate(&s, P0, jace, i, vec![], Payment::default()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Object(jace), Target::Object(cub)]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 6);
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );

    // The cast trigger: two kinds on the target, so a choice.
    let oil = CounterKind::Named("oil".into());
    let s = Scenario::new()
        .battlefield(P0, &[ICHORMOON_GAUNTLET, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &BEAR_CUB, oil.clone(), 1)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let labels = queries::choice_labels(&s);
    let oil_option = labels.iter().position(|l| l == "oil").expect("labelled");
    assert!(labels.iter().any(|l| l == "+1/+1"), "{labels:?}");
    let s = option(&s, P0, oil_option);
    assert_eq!(s.object(cub).unwrap().counter(&oil), 2);
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );

    // "[−12]: Take an extra turn after this one."
    let s = Scenario::new()
        .battlefield(P0, &[ICHORMOON_GAUNTLET, JACE_THE_PERFECTED_MIND])
        .counters(P0, &JACE_THE_PERFECTED_MIND, CounterKind::Loyalty, 7)
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_THE_PERFECTED_MIND).unwrap();
    let i = ability_index(&s, jace, "Take an extra turn");
    let s = resolve_top(&activate(&s, P0, jace, i, vec![], Payment::default()).unwrap());
    assert_eq!(
        s.object(jace).map(|o| o.counter(&CounterKind::Loyalty)),
        None,
        "0 loyalty: gone"
    );
    assert_eq!(s.turn.extra_turns.len(), 1);
}

/// Tekuthal, Inquiry Dominus: "If you would proliferate, proliferate twice
/// instead. {1}{U/P}{U/P}, Remove three counters from among other
/// artifacts, creatures, and planeswalkers you control: Put an
/// indestructible counter on Tekuthal."
#[test]
fn tekuthal_proliferates_twice_and_grows_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[TEKUTHAL_INQUIRY_DOMINUS, BEAR_CUB, SOL_RING])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &SOL_RING, CounterKind::Named("oil".into()), 1)
        .hand(P0, &[STEADY_PROGRESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        4,
        "proliferated twice"
    );

    let s = Scenario::new()
        .battlefield(P0, &[TEKUTHAL_INQUIRY_DOMINUS, BEAR_CUB, SOL_RING])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &SOL_RING, CounterKind::Named("oil".into()), 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let tekuthal = s
        .find_on_battlefield(P0, &TEKUTHAL_INQUIRY_DOMINUS)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, tekuthal, "Put an indestructible counter");
    let payment = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![
            (cub, CounterKind::PlusOnePlusOne, 2),
            (ring, CounterKind::Named("oil".into()), 1),
        ])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, tekuthal, i, vec![], payment).unwrap());
    assert_eq!(
        s.object(tekuthal)
            .unwrap()
            .counter(&CounterKind::Named("indestructible".into())),
        1
    );
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(
        s.object(ring)
            .unwrap()
            .counter(&CounterKind::Named("oil".into())),
        0
    );
}

/// Jace, the Perfected Mind: "Compleated ({U/P} can be paid with {U} or 2
/// life. If life was paid, this planeswalker enters with two fewer loyalty
/// counters.)"
#[test]
fn jace_the_perfected_mind_enters_with_two_fewer_loyalty_if_life_was_paid() {
    let cast_jace = |life: u32| {
        let s = Scenario::new()
            .mana(P0, ManaType::Blue, 4)
            .hand(P0, &[JACE_THE_PERFECTED_MIND])
            .build();
        let paid = Payment {
            phyrexian_life: life,
            ..Payment::from_pool()
        };
        resolve_top(&try_cast(&s, P0, &JACE_THE_PERFECTED_MIND, vec![], paid).unwrap())
    };
    let loyalty = |s: &GameState| {
        let jace = s.find_on_battlefield(P0, &JACE_THE_PERFECTED_MIND).unwrap();
        s.object(jace).unwrap().counter(&CounterKind::Loyalty)
    };
    let with_mana = cast_jace(0);
    assert_eq!(loyalty(&with_mana), 5);
    assert_eq!(with_mana.player(P0).life, 20);
    let with_life = cast_jace(1);
    assert_eq!(loyalty(&with_life), 3);
    assert_eq!(with_life.player(P0).life, 18);
}

/// Jace, the Perfected Mind: "+1: Until your next turn, up to one target
/// creature gets -3/-0." and "−X: Target player mills three times X cards."
#[test]
fn jace_the_perfected_mind_shrinks_a_creature_and_mills_three_times_x() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_THE_PERFECTED_MIND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P1, 10)
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_THE_PERFECTED_MIND).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let plus = ability_index(&s, jace, "+1:");
    let shrunk = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            plus,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(shrunk.power(bears), Some(-1));
    assert_eq!(
        shrunk.object(jace).unwrap().counter(&CounterKind::Loyalty),
        6
    );
    let minus_x = ability_index(&s, jace, "−X:");
    let milled = resolve_top(
        &activate_x(
            &s,
            P0,
            jace,
            minus_x,
            vec![Target::Player(P1)],
            Payment::default(),
            2,
        )
        .unwrap(),
    );
    assert_eq!(milled.player(P1).graveyard.len(), 6);
    assert_eq!(milled.player(P1).library.len(), 4);
    assert_eq!(
        milled.object(jace).unwrap().counter(&CounterKind::Loyalty),
        3
    );
}

/// Blade of Shared Souls: For Mirrodin!, and "Whenever this Equipment
/// becomes attached to a creature, for as long as this Equipment remains
/// attached to it, you may have that creature become a copy of another
/// target creature you control."
#[test]
fn blade_of_shared_souls_copies_another_creature_while_attached() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[BLADE_OF_SHARED_SOULS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    // For Mirrodin! attaches it to the Rebel, which triggers the Blade.
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BLADE_OF_SHARED_SOULS,
        vec![],
        Payment::from_pool(),
    )));
    let blade = s.find_on_battlefield(P0, &BLADE_OF_SHARED_SOULS).unwrap();
    let rebel = s.object(blade).unwrap().attached_to.expect("attached");
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    // "Another" target creature: not the Rebel it became attached to.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(rebel)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let chosen = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(is_optional(&chosen));
    // Yes: the Rebel becomes a copy of the Hill Giant.
    let copy = option(&chosen, P0, 1);
    assert_eq!(copy.characteristics(rebel).unwrap().name, "Hill Giant");
    assert_eq!(
        (copy.power(rebel), copy.toughness(rebel)),
        (Some(3), Some(3))
    );
    // No: it stays a Rebel.
    let declined = option(&chosen, P0, 0);
    assert_eq!(declined.characteristics(rebel).unwrap().name, "Rebel Token");
    // Equip {2} to the Grizzly Bears: the Rebel stops being a copy and the
    // Bears may become a copy of the Hill Giant.
    let mut s = copy;
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 2);
    let equip = ability_index(&s, blade, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            blade,
            equip,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.characteristics(rebel).unwrap().name, "Rebel Token");
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let s = option(&s, P0, 1);
    assert_eq!(s.characteristics(bears).unwrap().name, "Hill Giant");
}

/// Blade of Shared Souls: copying a land that's a creature for the turn, the
/// equipped creature stops being one, so the Blade comes off (704.5n) and
/// the copying ends (its ruling).
#[test]
fn blade_of_shared_souls_comes_off_a_copy_that_isnt_a_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, TREETOP_VILLAGE, BLADE_OF_SHARED_SOULS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let village = bf(&s, P0, &TREETOP_VILLAGE);
    let blade = bf(&s, P0, &BLADE_OF_SHARED_SOULS);
    let s = use_ability(&s, P0, &TREETOP_VILLAGE, "becomes", vec![]).unwrap();
    let s = resolve_top(&s);
    let target = vec![Target::Object(bears)];
    let s = use_ability(&s, P0, &BLADE_OF_SHARED_SOULS, "Equip", target).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(village)]));
    let s = option(&s, P0, 1);
    assert_eq!(s.object(blade).unwrap().attached_to, None);
    assert_eq!(s.characteristics(bears).unwrap().name, "Grizzly Bears");
}

/// Blade of Shared Souls: the copy lasts as long as the Blade stays
/// attached (rule 611.2b), past the end of the turn.
#[test]
fn blade_of_shared_souls_copy_outlasts_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[BLADE_OF_SHARED_SOULS])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BLADE_OF_SHARED_SOULS,
        vec![],
        Payment::from_pool(),
    )));
    let blade = s.find_on_battlefield(P0, &BLADE_OF_SHARED_SOULS).unwrap();
    let rebel = s.object(blade).unwrap().attached_to.expect("attached");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let s = option(&s, P0, 1);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.characteristics(rebel).unwrap().name, "Hill Giant");
}
