//! Targets (rule 115): changing any targets (115.7c-e, Sideswipe), a
//! modal spell keeps its mode when retargeted (115.8, Bolt Bend on
//! Abrade), and "a spell that targets only ..." (115.9c, Leyline of
//! Resonance), and one object chosen for two instances of "target" isn't
//! followed by the second after the first moved it (115.3, 400.7, 608.2b,
//! Badlands Revival).

use crate::common::*;

use crate::cards::ids::*;

use mtg_engine::effect::{CardDestination, CardSource, RestDestination};
use mtg_engine::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine::target::{ControllerFilter, FilterZone};

use mtg_engine::*;

#[test]
fn a_spell_that_targets_only_your_creature_is_copied() {
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_OF_RESONANCE, BEAR_CUB, PLAINS])
        .hand(P0, &[FLEETING_FLIGHT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = cast(
        &s,
        P0,
        &FLEETING_FLIGHT,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
    );
    assert_eq!(s.stack.len(), 2, "Leyline triggered");
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);

    let s = resolve_top(&s);
    let s = resolve_top(&s);

    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

#[test]
fn a_spell_that_targets_something_else_isnt_copied() {
    // Rule 115.9c: the one target must be a creature its caster controls.
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_OF_RESONANCE, PLAINS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FLEETING_FLIGHT])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);

    let s = cast(
        &s,
        P0,
        &FLEETING_FLIGHT,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
    );

    assert_eq!(s.stack.len(), 1);
}

#[test]
fn any_targets_of_a_spell_may_be_changed() {
    // Rule 115.7c: Sideswipe turns Lava Spike on its caster.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LAVA_SPIKE, SIDESWIPE])
        .build();
    let m = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::tap(&m[..1]),
    );
    let spike = s.stack[0].source_object();
    let s = cast(
        &s,
        P0,
        &SIDESWIPE,
        vec![Target::Object(spike)],
        Payment::tap(&m[1..]),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);

    let s = resolve_top(&s);

    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 707.10c / 115.1: a copy put onto the stack with a new target
/// makes that creature "become the target" of a spell you control: Heartfire
/// Hero's valiant triggers for Reverberate's copy of Giant Growth.
#[test]
fn a_copys_new_target_becomes_its_target() {
    let s = Scenario::new()
        .battlefield(P0, &[HEARTFIRE_HERO, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, REVERBERATE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let hero = s.find_on_battlefield(P0, &HEARTFIRE_HERO).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let growth = s.stack[0].source_object();
    let s = cast(
        &s,
        P0,
        &REVERBERATE,
        vec![Target::Object(growth)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(hero)]);
    assert_eq!(s.stack.len(), 3, "Giant Growth, its copy, valiant");
    let s = resolve_top(&s);
    assert_eq!(
        s.object(hero)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Rule 115.1: a creature chosen by two instances of the word "target"
/// becomes the target of that spell once: ward triggers once.
#[test]
fn a_creature_targeted_twice_by_one_spell_becomes_its_target_once() {
    let warded = CardDefinition::creature_token("Warded", &[Color::Green], &["Beast"], 10, 10)
        .with_ability(Ability::ward("{1}", 0));
    let s = Scenario::new()
        .hand(P0, &[CONDUCT_ELECTRICITY])
        .permanent(P1, warded)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let token = s.find_on_battlefield_named(P1, "Warded").unwrap();
    let s = cast(
        &s,
        P0,
        &CONDUCT_ELECTRICITY,
        vec![Target::Object(token), Target::Object(token)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the spell and one ward trigger");
}

fn abrade_then_bolt_bend() -> (GameState, Vec<ObjectId>) {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 6])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, CHROMATIC_SPHERE])
        .hand(P0, &[ABRADE, BOLT_BEND])
        .build();
    let m = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = cast_mode(
        &s,
        P0,
        &ABRADE,
        vec![Target::Object(bears[0])],
        Payment::tap(&m[..2]),
        Some(0),
    );
    let abrade = s.stack[0].source_object();
    let s = cast(
        &s,
        P0,
        &BOLT_BEND,
        vec![Target::Object(abrade)],
        Payment::tap(&m[2..]),
    );
    (resolve_top(&s), bears)
}

#[test]
fn retargeting_a_modal_spell_keeps_its_mode() {
    // Rules 115.8 / 700.2f: Abrade's "3 damage to target creature" mode can't become
    // "destroy target artifact" by retargeting.
    let (s, bears) = abrade_then_bolt_bend();
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    let err = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(sphere)],
        },
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(!matches!(err, InvalidAction::NoDecisionPending), "{err}");

    let s = choose_targets(&s, P0, vec![Target::Object(bears[1])]);
    let s = resolve_top(&s);

    assert!(s.object(bears[0]).is_some());
    assert!(
        s.object(bears[1]).is_none(),
        "the other bear took the 3 damage"
    );
}

/// "Change the target of target spell or ability with a single target."
fn redirect() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-redirect"), "Test Redirect", "{0}").spell(
        vec![TargetSpec::spell_or_ability_with_single_target()],
        Effect::change_target(0),
    )
}

/// Rules 115.1d / 115.7b: an activated ability with a single target can be
/// targeted, and its target changed.
#[test]
fn the_target_of_an_ability_with_a_single_target_can_be_changed() {
    let pinger = CardDefinition::creature(
        OracleId::new("test-pinger"),
        "Test Pinger",
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![Cost::Tap],
        vec![TargetSpec::any_target()],
        Effect::damage(1, 0),
    ));
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P1, pinger)
        .card_in_hand(P0, redirect())
        .build();
    let pinger = s.find_on_battlefield_named(P1, "Test Pinger").unwrap();
    let s = activate(
        &s,
        P1,
        pinger,
        0,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let card = s.find_in_hand_named(P0, "Test Redirect").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(ability)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 19);
}

/// Rule 115.7a: "change the target" must change it to another legal
/// target when there is one; when there's none, it stays, with nothing to
/// choose.
#[test]
fn changing_the_target_needs_another_legal_target() {
    let bolt_at = |creatures: &[OracleId]| {
        let zap = CardDefinition::instant(OracleId::new("test-zap"), "Zap", "{0}")
            .spell(vec![TargetSpec::creature()], Effect::damage(3, 0));
        let s = Scenario::new()
            .battlefield(P1, creatures)
            .card_in_hand(P0, zap)
            .card_in_hand(P0, redirect())
            .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let zap = s.find_in_hand_named(P0, "Zap").unwrap();
        let s = cast_from(&s, P0, zap, vec![Target::Object(bear)], Payment::default()).unwrap();
        let spell = s.stack[0].source_object();
        let card = s.find_in_hand_named(P0, "Test Redirect").unwrap();
        let s = resolve_top(
            &cast_from(
                &s,
                P0,
                card,
                vec![Target::Object(spell)],
                Payment::default(),
            )
            .unwrap(),
        );
        (s, bear)
    };
    let (s, bear) = bolt_at(&[BEAR_CUB, SAVANNAH_LIONS]);
    // The decision carries the target now; keeping it is refused (115.7a).
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::NewTargets {
                must_change: true,
                current,
                ..
            },
        ..
    }) = &s.pending
    else {
        panic!("expected a must-change retarget, got {:?}", s.pending);
    };
    assert_eq!(current, &vec![Target::Object(bear)]);
    let words = mtg_engine::queries::pending_description(&s).expect("described");
    assert_eq!(words.text, "Choose a new target for Zap");
    assert_eq!(
        words.detail.as_deref(),
        Some("It targets Bear Cub; that target must change to another legal one.")
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: current.clone(),
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "the same target isn't a change"
    );
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    // So it isn't offered either.
    let query = mtg_engine::queries::TargetQuery::default();
    let options = mtg_engine::queries::target_options(&s, P0, &query).unwrap();
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].legal, vec![Target::Object(lions)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.object(lions).is_none() && s.object(bear).is_some());

    let (alone, bear) = bolt_at(&[BEAR_CUB]);
    assert!(alone.pending.is_none(), "{:?}", alone.pending);
    assert_eq!(alone.stack[0].targets, vec![Target::Object(bear)]);
}

/// Rule 115.7b: a spell with two targets isn't one "with a single target".
#[test]
fn a_spell_with_two_targets_hasnt_a_single_target() {
    let fork = CardDefinition::instant(OracleId::new("test-fork"), "Test Fork", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::damage(1, 0),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .card_in_hand(P0, fork)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Fork").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(bear), Target::Object(lions)],
        Payment::default(),
    )
    .unwrap();
    let fork = s.stack[0].source_object();
    let spec = TargetSpec::spell_or_ability_with_single_target();
    assert!(
        !s.legal_targets(&spec, P0, None)
            .contains(&Target::Object(fork))
    );
}

/// "Up to one target creature gets +1/+1 until end of turn. Up to one
/// target creature gets -1/-1 until end of turn."
fn grow_and_shrink() -> CardDefinition {
    CardDefinition::instant(
        OracleId::new("test-grow-and-shrink"),
        "Grow and Shrink",
        "{0}",
    )
    .spell(
        vec![
            TargetSpec::creature().optional(),
            TargetSpec::creature().optional().separate_word(),
        ],
        Effect::seq(vec![Effect::pump(0, 1, 1), Effect::pump(1, -1, -1)]),
    )
}

fn cast_grow_and_shrink(targets: Vec<Target>) -> Result<(GameState, ObjectId), InvalidAction> {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, grow_and_shrink())
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.player(P0).hand[0];
    let targets = targets
        .into_iter()
        .map(|t| {
            if t == Target::Object(ObjectId(u32::MAX)) {
                Target::Object(bear)
            } else {
                t
            }
        })
        .collect();
    let s = cast_from(&s, P0, card, targets, Payment::default())?;
    Ok((resolve_top(&s), bear))
}

const BEAR: Target = Target::Object(ObjectId(u32::MAX));

#[test]
fn an_earlier_optional_target_may_be_left_unchosen() {
    // Rule 601.2c: no creature for the first "up to one", the Bear Cub for
    // the second: it gets only -1/-1.
    let (s, bear) = cast_grow_and_shrink(vec![Target::Unchosen, BEAR]).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(1), Some(1)));
}

#[test]
fn trailing_unchosen_targets_are_the_same_as_none() {
    let (s, bear) = cast_grow_and_shrink(vec![BEAR, Target::Unchosen]).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    let (s, bear) = cast_grow_and_shrink(vec![Target::Unchosen, Target::Unchosen]).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
}

#[test]
fn a_copys_unchosen_target_stays_unchosen() {
    // Rules 707.10c / 115.7: the copy may change its chosen targets, but a
    // target left unchosen (601.2c) can't be given one.
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_OF_RESONANCE, BEAR_CUB])
        .card_in_hand(P0, grow_and_shrink())
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.player(P0).hand[0];
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Unchosen, Target::Object(bear)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "Leyline triggered");
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear), Target::Object(bear)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Unchosen, Target::Object(bear)]);
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some(), "-1/-1 twice");
}

/// Rules 601.2c / 707.10c / 115.7d: how many targets a spell has is settled
/// as it's cast. Where it was left without one, also by naming fewer, its
/// copy can't be given one, nor can the spell itself ("you may choose new
/// targets for target spell"); none is offered there, and with no target at
/// all nothing is asked.
#[test]
fn new_targets_dont_add_a_target() {
    let again = CardDefinition::instant(OracleId::new("test-again"), "Again", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::copy_spell(Objects::Target(0)),
    );
    let aside = CardDefinition::instant(OracleId::new("test-aside"), "Aside", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::ChangeAnyTargetsOfTarget {
            target: Objects::Target(0),
        },
    );
    let start = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .card_in_hand(P0, grow_and_shrink())
        .card_in_hand(P0, again)
        .card_in_hand(P0, aside)
        .build();
    let bear = Target::Object(start.find_on_battlefield(P0, &BEAR_CUB).unwrap());
    let lions = Target::Object(start.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap());
    let none = Target::Unchosen;
    for name in ["Again", "Aside"] {
        for targets in [
            vec![],
            vec![none],
            vec![none; 2],
            vec![bear],
            vec![bear, none],
        ] {
            let case = format!("{name} on {targets:?}");
            let card = start.player(P0).hand[0];
            let s = cast_from(&start, P0, card, targets.clone(), Payment::default()).unwrap();
            let spell = Target::Object(s.stack[0].source_object());
            let card = s.find_in_hand_named(P0, name).unwrap();
            let s = cast_from(&s, P0, card, vec![spell], Payment::default()).unwrap();
            let s = resolve_top(&s);
            if targets.first().is_none_or(|t| *t == none) {
                assert!(s.pending.is_none(), "{case}: {:?}", s.pending);
                assert_eq!(s.stack.len(), if name == "Again" { 2 } else { 1 }, "{case}");
                continue;
            }
            let query = mtg_engine::queries::TargetQuery::default();
            let offered = mtg_engine::queries::target_options(&s, P0, &query).unwrap();
            assert_eq!(offered[0].legal, [bear, lions], "{case}");
            assert!(offered[1].legal.is_empty(), "{case}: {:?}", offered[1]);
            let choose = |targets: Vec<Target>| {
                let action = GameAction::ChooseTargets {
                    player: P0,
                    targets,
                };
                apply(&s, action, &ApplyFlags::NONE)
            };
            assert!(choose(vec![lions, bear]).is_err(), "{case}");
            assert!(choose(vec![none, bear]).is_err(), "{case}");
            assert!(choose(vec![none]).is_err(), "{case}: it has one");
            assert!(choose(vec![]).is_err(), "{case}: it has one");
            for new in [vec![lions], vec![lions, none], vec![bear]] {
                let s = choose(new.clone()).unwrap_or_else(|e| panic!("{case}: {e}"));
                assert_eq!(s.stack.last().unwrap().targets[0], new[0], "{case}");
            }
        }
    }
}

/// Rules 601.2c-d / 707.10 / 115.7d-f: new targets for "up to X target
/// creatures", and for damage divided among any number of them, are just as
/// many as were chosen, whatever X is by now. Any of them may stay, even one
/// that's no legal target any more, in whichever order they're named, and the
/// damage stays divided as it was.
#[test]
fn new_targets_are_as_many_as_it_had() {
    let creature = |name: &str, kind: &str| {
        CardDefinition::creature(OracleId::new(name), name, "{0}", &[kind], 1, 5)
    };
    let instant = |name: &str, targets, effect| {
        CardDefinition::instant(OracleId::new(name), name, "{0}").spell(targets, effect)
    };
    let mine = ObjectFilter::creature().you_control();
    let x = Amount::Aggregate {
        over: Objects::Matching(mine.clone()),
        what: Aggregate::Count,
    };
    let weaken = instant(
        "Weaken",
        vec![TargetSpec::creature().up_to(x.clone())],
        Effect::Pump {
            what: Objects::EachTarget,
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(-1),
        },
    );
    let split = instant(
        "Split",
        vec![TargetSpec::creature().divided_amount(x)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    );
    let shy = ObjectFilter::creature().subtype("Shy");
    let meanwhile = Effect::seq(vec![
        Effect::Destroy(Objects::Matching(mine)),
        Effect::gain_keyword(Objects::Matching(shy), Keyword::Hexproof),
    ]);
    let again = Effect::copy_spell(Objects::Target(0));
    let start = Scenario::new()
        .permanent(P0, creature("Elk", "Beast"))
        .permanent(P0, creature("Fox", "Beast"))
        .permanent(P0, creature("Gnu", "Beast"))
        .permanent(P1, creature("Ape", "Beast"))
        .permanent(P1, creature("Bat", "Shy"))
        .permanent(P1, creature("Cat", "Beast"))
        .permanent(P1, creature("Dog", "Shy"))
        .card_in_hand(P0, weaken)
        .card_in_hand(P0, split)
        .card_in_hand(P0, instant("Meanwhile", vec![], meanwhile))
        .card_in_hand(
            P0,
            instant(
                "Again",
                vec![TargetSpec::object(ObjectFilter::spell())],
                again,
            ),
        )
        .build();
    let [ape, bat, cat, dog] = ["Ape", "Bat", "Cat", "Dog"]
        .map(|name| Target::Object(start.find_on_battlefield_named(P1, name).unwrap()));
    let cast = |s: &GameState, name: &str, targets: Vec<Target>| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, card, targets, Payment::default()).unwrap()
    };
    for (name, had, good, bad) in [
        (
            "Weaken",
            vec![ape, bat],
            vec![
                vec![bat, ape],
                vec![cat, bat],
                vec![bat, cat],
                vec![ape, cat],
            ],
            vec![
                vec![ape],
                vec![ape, bat, cat],
                vec![ape, dog],
                vec![bat, bat],
            ],
        ),
        (
            "Split",
            vec![ape, ape, bat],
            vec![
                vec![bat, ape, ape],
                vec![cat, cat, bat],
                vec![bat, cat, cat],
            ],
            vec![
                vec![ape, bat],
                vec![cat, bat, bat],
                vec![ape, bat, cat],
                vec![ape, ape, ape],
                vec![ape, ape, bat, bat],
            ],
        ),
    ] {
        let s = cast(&start, name, had.clone());
        let spell = Target::Object(s.stack[0].source_object());
        let s = resolve_top(&cast(&s, "Meanwhile", vec![]));
        let s = resolve_top(&cast(&s, "Again", vec![spell]));
        let query = mtg_engine::queries::TargetQuery::default();
        let offered = mtg_engine::queries::target_options(&s, P0, &query).unwrap();
        assert_eq!(offered.len(), 1);
        let offered = &offered[0];
        assert_eq!(offered.legal, [ape, cat, bat], "{name}");
        assert_eq!(
            (offered.max_count, offered.exact),
            (Some(2), true),
            "{name}"
        );
        assert_eq!(offered.none_label, None, "{name}");
        let units = (name == "Split").then_some(3);
        assert_eq!(offered.divide_total, units, "{name}");
        let words = mtg_engine::queries::pending_description(&s).unwrap();
        assert_eq!(
            words.detail.as_deref(),
            Some("It targets Ape and Bat; you may keep those targets."),
            "{name}"
        );
        let choose = |targets: &Vec<Target>| {
            let action = GameAction::ChooseTargets {
                player: P0,
                targets: targets.clone(),
            };
            apply(&s, action, &ApplyFlags::NONE)
        };
        for new in good.iter().chain([&had]) {
            let s = choose(new).unwrap_or_else(|e| panic!("{name} {new:?}: {e}"));
            let mut now = s.stack.last().unwrap().targets.clone();
            // Those it had stay where they were.
            let place = |t: Target| had.iter().position(|old| *old == t);
            assert!(place(bat).is_none_or(|i| now[i] == bat || !new.contains(&bat)));
            let mut new = new.clone();
            now.sort_by_key(|t| format!("{t:?}"));
            new.sort_by_key(|t| format!("{t:?}"));
            assert_eq!(now, new, "{name}");
        }
        for new in &bad {
            assert!(choose(new).is_err(), "{name} {new:?}");
        }
    }
}

#[test]
fn a_required_target_cant_be_left_unchosen() {
    // "Target creature gets +1/+1. Up to one target creature gets -1/-1":
    // the first can't be skipped.
    let spell = CardDefinition::instant(OracleId::new("test-must-grow"), "Must Grow", "{0}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().optional().separate_word(),
        ],
        Effect::seq(vec![Effect::pump(0, 1, 1), Effect::pump(1, -1, -1)]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, spell)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.player(P0).hand[0];
    let err = cast_from(
        &s,
        P0,
        card,
        vec![Target::Unchosen, Target::Object(bear)],
        Payment::default(),
    )
    .unwrap_err();
    assert!(
        matches!(err, InvalidAction::IllegalTarget { index: 0, .. }),
        "got {err:?}"
    );
}

/// Rules 115.7d / 115.7e / 115.3: new targets for a copy are checked as a
/// whole: "one or two target creatures" can't become the same creature
/// twice, though a target may be left as it was.
#[test]
fn new_targets_are_checked_together() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SILVERQUILL_THE_DISPUTANT,
                SAVANNAH_LIONS,
                SERRA_ANGEL,
                BEAR_CUB,
            ],
        )
        .hand(P0, &[PREDICTIVE_PREPARATIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &PREDICTIVE_PREPARATIONS,
        vec![Target::Object(angel), Target::Object(cub)],
        Payment {
            additional: vec![AdditionalCost::Casualty(lions)],
            ..Payment::from_pool()
        },
    );
    // The casualty trigger copies it; its controller may choose new targets.
    let mut s = resolve_top(&s);
    for _ in 0..3 {
        match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => break,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            }) => s = option(&s, P0, 1),
            other => panic!("expected new targets, got {other:?}"),
        }
    }
    let twice = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(angel), Target::Object(angel)],
        },
        &ApplyFlags::NONE,
    );
    assert!(twice.is_err(), "the same creature twice");
    let swapped = choose_targets(&s, P0, vec![Target::Object(cub), Target::Object(angel)]);
    assert!(swapped.pending.is_none());
    let silverquill = s
        .find_on_battlefield(P0, &SILVERQUILL_THE_DISPUTANT)
        .unwrap();
    let one_changed = choose_targets(
        &s,
        P0,
        vec![Target::Object(angel), Target::Object(silverquill)],
    );
    assert!(one_changed.pending.is_none());
}

// ----- Requirements on targets as a whole, and the number of targets (rule
// 601.2c)

fn test_creature(id: &str, subtypes: &[&str], power: i32) -> CardDefinition {
    CardDefinition::creature(OracleId::new(id), id, "{1}", subtypes, power, power)
}

/// Casts the inline spell `card` (put in P0's hand) with these targets.
fn cast_inline(
    scenario: Scenario,
    card: CardDefinition,
    targets: impl Fn(&GameState) -> Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let name = card.name.clone();
    let s = scenario.card_in_hand(P0, card).build();
    let id = s.find_in_hand_named(P0, &name).unwrap();
    cast_from(&s, P0, id, targets(&s), Payment::default())
}

fn graveyard_card(s: &GameState, card: &OracleId) -> Target {
    Target::Object(s.find_in_graveyard(P0, card).unwrap())
}

fn return_to_battlefield() -> Effect {
    Effect::PutOntoBattlefield {
        what: Objects::EachTarget,
        owner_controls: false,
        under: None,
        attached_to: None,
        tapped: false,
        counters: vec![],
    }
}

/// Rule 601.2c: targets are chosen in order, so "target opponent and target
/// creature they control" refers to the opponent chosen first: another
/// opponent's creature can't be chosen, though both are listed as
/// candidates before the opponent is known.
#[test]
fn a_target_described_by_an_earlier_target() {
    let spell = CardDefinition::sorcery(OracleId::new("test-duel"), "Duel", "{0}").spell(
        vec![
            TargetSpec::opponent(),
            TargetSpec::object(ObjectFilter::creature().controlled_by_target(0)),
        ],
        Effect::Destroy(Objects::Target(1)),
    );
    let scenario = || {
        Scenario::new()
            .players(3)
            .battlefield(P1, &[BEAR_CUB])
            .battlefield(PlayerId(2), &[SERRA_ANGEL])
    };
    let bear = |s: &GameState| s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = |s: &GameState| s.find_on_battlefield(PlayerId(2), &SERRA_ANGEL).unwrap();
    let listed = scenario().build();
    let candidates = listed.legal_targets(&spell.spell_ability().unwrap().targets[1], P0, None);
    assert!(candidates.contains(&Target::Object(bear(&listed))));
    assert!(candidates.contains(&Target::Object(angel(&listed))));
    assert!(matches!(
        cast_inline(scenario(), spell.clone(), |s| vec![
            Target::Player(P1),
            Target::Object(angel(s))
        ]),
        Err(InvalidAction::IllegalTarget { index: 1, .. })
    ));
    let s = cast_inline(scenario(), spell, |s| {
        vec![Target::Player(P1), Target::Object(bear(s))]
    })
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Rule 601.2c: "up to three target creature cards with total mana value
/// 3 or less" (Scout for Survivors): the targets' mana values together.
#[test]
fn targets_with_a_total_mana_value_limit() {
    let scout = || {
        CardDefinition::sorcery(OracleId::new("test-scout"), "Scout", "{0}").spell(
            vec![
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .you_own(),
                )
                .up_to(Amount::Fixed(3))
                .together(Together::TotalManaValueAtMost(Amount::Fixed(3))),
            ],
            return_to_battlefield(),
        )
    };
    let yard = || Scenario::new().graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS, SIEGE_WURM]);
    // Bear Cub (2) and Savannah Lions (1): 3.
    let s = cast_inline(yard(), scout(), |s| {
        vec![
            graveyard_card(s, &BEAR_CUB),
            graveyard_card(s, &SAVANNAH_LIONS),
        ]
    })
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    // Siege Wurm alone is too much.
    assert!(matches!(
        cast_inline(yard(), scout(), |s| vec![graveyard_card(s, &SIEGE_WURM)]),
        Err(InvalidAction::InvalidChoice { .. })
    ));
    // More than three targets: never.
    let four = Scenario::new().graveyard(P0, &[SAVANNAH_LIONS; 4]);
    let lions = |s: &GameState| {
        s.player(P0)
            .graveyard
            .iter()
            .map(|id| Target::Object(*id))
            .collect()
    };
    assert!(matches!(
        cast_inline(four, scout(), lions),
        Err(InvalidAction::WrongTargetCount { .. })
    ));
}

/// Rule 601.2c: "two target creatures you control that share a creature
/// type" (Secret Tunnel); an object that is every creature type shares
/// each (205.3m).
#[test]
fn targets_that_share_a_creature_type() {
    let tunnel = || {
        CardDefinition::instant(OracleId::new("test-tunnel"), "Tunnel", "{0}").spell(
            vec![
                TargetSpec::creature()
                    .you_control()
                    .together(Together::Share(SharedQuality::CreatureType)),
                TargetSpec::creature().you_control(),
            ],
            Effect::Tap(Objects::EachTarget),
        )
    };
    let board = || {
        Scenario::new()
            .permanent(P0, test_creature("elf-a", &["Elf", "Warrior"], 1))
            .permanent(P0, test_creature("elf-b", &["Elf", "Druid"], 1))
            .permanent(P0, test_creature("goblin", &["Goblin"], 1))
            .permanent(
                P0,
                test_creature("shifter", &["Shapeshifter"], 1)
                    .with_keywords(&[Keyword::Changeling]),
            )
    };
    let pick = |a: &'static str, b: &'static str| {
        move |s: &GameState| {
            vec![
                Target::Object(s.find_on_battlefield_named(P0, a).unwrap()),
                Target::Object(s.find_on_battlefield_named(P0, b).unwrap()),
            ]
        }
    };
    assert!(cast_inline(board(), tunnel(), pick("elf-a", "elf-b")).is_ok());
    assert!(cast_inline(board(), tunnel(), pick("goblin", "shifter")).is_ok());
    assert!(matches!(
        cast_inline(board(), tunnel(), pick("elf-a", "goblin")),
        Err(InvalidAction::InvalidChoice { .. })
    ));
    // Beside the first, only what shares a type with it is offered.
    let s = board().card_in_hand(P0, tunnel()).build();
    let named = |name| Target::Object(s.find_on_battlefield_named(P0, name).unwrap());
    let second = |chosen: Vec<Target>| {
        let query = queries::TargetQuery {
            source: Some(s.player(P0).hand[0]),
            chosen,
            ..Default::default()
        };
        let second = queries::target_options(&s, P0, &query).unwrap().remove(1);
        assert!(second.depends_on_earlier);
        second.legal
    };
    assert_eq!(second(vec![]).len(), 4);
    let beside = second(vec![named("elf-a")]);
    assert!(beside.contains(&named("elf-b")) && beside.contains(&named("shifter")));
    assert!(!beside.contains(&named("goblin")));
}

/// Rule 601.2c: "two target nonland permanents that share a card type"
/// (Burglar's Plot).
#[test]
fn targets_that_share_a_card_type() {
    let plot = || {
        CardDefinition::instant(OracleId::new("test-plot"), "Plot", "{0}").spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land))
                    .together(Together::Share(SharedQuality::CardType)),
                TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land)),
            ],
            Effect::Tap(Objects::EachTarget),
        )
    };
    let board = || {
        Scenario::new()
            .permanent(P0, test_creature("bear", &["Bear"], 2))
            .permanent(P1, test_creature("wolf", &["Wolf"], 2))
            .permanent(
                P1,
                CardDefinition::artifact(OracleId::new("relic"), "relic", "{1}"),
            )
    };
    let pick = |a: &'static str, pa: PlayerId, b: &'static str, pb: PlayerId| {
        move |s: &GameState| {
            vec![
                Target::Object(s.find_on_battlefield_named(pa, a).unwrap()),
                Target::Object(s.find_on_battlefield_named(pb, b).unwrap()),
            ]
        }
    };
    assert!(cast_inline(board(), plot(), pick("bear", P0, "wolf", P1)).is_ok());
    assert!(cast_inline(board(), plot(), pick("bear", P0, "relic", P1)).is_err());
}

/// Rules 115.3 / 201.2c: "up to six target creature cards with different
/// names" (Behold the Sinister Six!).
#[test]
fn targets_with_different_names() {
    let six = || {
        CardDefinition::sorcery(OracleId::new("test-six"), "Six", "{0}").spell(
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature))
                    .up_to(Amount::Fixed(6))
                    .together(Together::DifferentNames),
            ],
            return_to_battlefield(),
        )
    };
    let yard = || Scenario::new().graveyard(P0, &[BEAR_CUB, BEAR_CUB, SAVANNAH_LIONS]);
    let all = |s: &GameState| {
        s.player(P0)
            .graveyard
            .iter()
            .map(|id| Target::Object(*id))
            .collect()
    };
    assert!(matches!(
        cast_inline(yard(), six(), all),
        Err(InvalidAction::InvalidChoice { .. })
    ));
    let s = cast_inline(yard(), six(), |s| {
        vec![
            graveyard_card(s, &BEAR_CUB),
            graveyard_card(s, &SAVANNAH_LIONS),
        ]
    })
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 1);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Rule 601.2c: "exile X target creatures" (Hide on the Ceiling): exactly
/// X, as announced.
#[test]
fn exactly_x_targets() {
    let hide = CardDefinition::instant(OracleId::new("test-hide"), "Hide", "{X}").spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::exile(Objects::EachTarget),
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .permanent(P1, test_creature("a", &[], 1))
        .permanent(P1, test_creature("b", &[], 1))
        .card_in_hand(P0, hide)
        .build();
    let card = s.find_in_hand_named(P0, "Hide").unwrap();
    let a = Target::Object(s.find_on_battlefield_named(P1, "a").unwrap());
    let b = Target::Object(s.find_on_battlefield_named(P1, "b").unwrap());
    let with_x2 = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card).targets(targets).x(2).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(matches!(
        with_x2(vec![a]),
        Err(InvalidAction::WrongTargetCount { .. })
    ));
    let s = resolve_top(&with_x2(vec![a, b]).unwrap());
    assert!(s.find_on_battlefield_named(P1, "a").is_none());
    assert!(s.find_on_battlefield_named(P1, "b").is_none());
}

/// Rule 601.2c (by 603.3d): "whenever you gain life, choose up to that
/// many target creatures you control" (Heroic Feast): the number of
/// targets is the life gained.
#[test]
fn up_to_that_many_targets_for_a_triggered_ability() {
    let feast = CardDefinition::enchantment(OracleId::new("test-feast"), "Feast", "{0}")
        .with_ability(Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![
                TargetSpec::creature()
                    .you_control()
                    .up_to(Amount::EventAmount),
            ],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ));
    let fountain = CardDefinition::artifact(OracleId::new("test-fountain"), "Fountain", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::gain_life(2),
        ));
    let s = Scenario::new()
        .permanent(P0, feast)
        .permanent(P0, fountain)
        .permanent(P0, test_creature("a", &[], 1))
        .permanent(P0, test_creature("b", &[], 1))
        .permanent(P0, test_creature("c", &[], 1))
        .build();
    let fountain = s.find_on_battlefield_named(P0, "Fountain").unwrap();
    let s = resolve_top(&activate(&s, P0, fountain, 0, vec![], Payment::default()).unwrap());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let each = |names: &[&str]| -> Vec<Target> {
        names
            .iter()
            .map(|n| Target::Object(s.find_on_battlefield_named(P0, n).unwrap()))
            .collect()
    };
    assert!(matches!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: each(&["a", "b", "c"]),
            },
            &ApplyFlags::NONE,
        ),
        Err(InvalidAction::WrongTargetCount { .. })
    ));
    let s = resolve_top(&choose_targets(&s, P0, each(&["a", "b"])));
    let counters = |n: &str| {
        s.object(s.find_on_battlefield_named(P0, n).unwrap())
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!((counters("a"), counters("b"), counters("c")), (1, 1, 0));
}

/// Rule 115.1: "counter target instant spell, sorcery spell, or triggered
/// ability" (Spider-Sense) is one target of three kinds; "target activated
/// or triggered ability you control from a creature source" (Echo) looks
/// at the ability's source.
#[test]
fn a_target_of_several_kinds_and_abilities_by_their_source() {
    let creature =
        CardDefinition::creature(OracleId::new("test-herald"), "Herald", "{0}", &[], 1, 1)
            .with_ability(Ability::when_enters(Effect::gain_life(1)));
    let s = Scenario::new().card_in_hand(P0, creature).build();
    let herald = s.find_in_hand_named(P0, "Herald").unwrap();
    // The creature spell on the stack, then its enters trigger.
    let spell_state = cast_from(&s, P0, herald, vec![], Payment::default()).unwrap();
    let creature_spell = spell_state.stack[0].source_object();
    let s = resolve_top(&spell_state);
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let trigger = s.stack[0].ability_id.unwrap();
    let sense = TargetSpec::with_filter(TargetFilter::AnyOf(vec![
        TargetFilter::Object(
            ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
        ),
        TargetFilter::stack_ability(ControllerFilter::Any).triggered_only(),
    ]));
    assert!(
        s.legal_targets(&sense, P1, None)
            .contains(&Target::Object(trigger))
    );
    assert!(
        !spell_state
            .legal_targets(&sense, P1, None)
            .contains(&Target::Object(creature_spell)),
        "a creature spell isn't an instant or sorcery spell"
    );
    let echo = |source: ObjectFilter| {
        TargetSpec::with_filter(
            TargetFilter::stack_ability(ControllerFilter::You).from_source(source),
        )
    };
    assert!(
        s.legal_targets(&echo(ObjectFilter::creature()), P0, None)
            .contains(&Target::Object(trigger))
    );
    assert!(
        !s.legal_targets(&echo(ObjectFilter::creature()), P1, None)
            .contains(&Target::Object(trigger)),
        "not an ability P1 controls"
    );
    assert!(
        !s.legal_targets(
            &echo(ObjectFilter::permanent().with_type(CardType::Enchantment)),
            P0,
            None
        )
        .contains(&Target::Object(trigger))
    );
}

/// Rule 115.4: "any other target" (Pain for All: other than the enchanted
/// creature).
#[test]
fn any_other_target() {
    let aura = CardDefinition::aura(
        OracleId::new("test-pain"),
        "Pain",
        "{0}",
        ObjectFilter::creature().you_control(),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = Scenario::new().permanent(P0, aura).add_to(&s);
    let aura = s.find_on_battlefield_named(P0, "Pain").unwrap();
    let mut s = s;
    s.object_mut(aura).unwrap().attached_to = Some(bear);
    let legal = s.legal_targets(
        &TargetSpec::any_other_target(ObjectFilter::attached()),
        P0,
        Some(aura),
    );
    assert!(legal.contains(&Target::Object(lions)));
    assert!(legal.contains(&Target::Player(P1)));
    assert!(!legal.contains(&Target::Object(bear)));
    assert!(!legal.contains(&Target::Object(aura)));
}

/// Rule 608.2d: "up to two creature cards with total mana value 6 or less
/// from among them" (Michelangelo's Technique): the chosen cards together.
#[test]
fn chosen_cards_with_a_total_mana_value_limit() {
    let technique = CardDefinition::sorcery(OracleId::new("test-technique"), "Technique", "{0}")
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 2,
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![Together::TotalManaValueAtMost(Amount::Fixed(6))],
            },
        );
    let s = Scenario::new()
        .library(P0, &[SIEGE_WURM, BEAR_CUB, SAVANNAH_LIONS])
        .card_in_hand(P0, technique)
        .build();
    let card = s.find_in_hand_named(P0, "Technique").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let lib = s.player(P0).library.clone();
    let find = |name: &str| {
        *lib.iter()
            .find(|id| s.object(**id).unwrap().card.name == name)
            .unwrap()
    };
    let (wurm, bear, lions) = (find("Siege Wurm"), find("Bear Cub"), find("Savannah Lions"));
    let answer = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(answer(vec![wurm]).is_err(), "7 is more than 6");
    let s = answer(vec![bear, lions]).unwrap();
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Rule 608.2d: "each player chooses any number of creatures they control
/// with total power 4 or less, then sacrifices all other creatures they
/// control" (Destined Confrontation).
#[test]
fn chosen_objects_with_a_total_power_limit() {
    let confrontation =
        CardDefinition::sorcery(OracleId::new("test-confrontation"), "Confrontation", "{0}").spell(
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::creature().controlled_by_that_player(),
                        count: Amount::Fixed(i32::MAX),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![Together::TotalPowerAtMost(Amount::Fixed(4))],
                    }
                    .named("chosen"),
                    Effect::sacrifice(Objects::Matching(
                        ObjectFilter::creature()
                            .controlled_by_that_player()
                            .other_than(Objects::named("chosen")),
                    )),
                ])),
            },
        );
    let s = Scenario::new()
        .permanent(P0, test_creature("a", &[], 2))
        .permanent(P0, test_creature("b", &[], 2))
        .permanent(P0, test_creature("c", &[], 3))
        .card_in_hand(P0, confrontation)
        .build();
    let card = s.find_in_hand_named(P0, "Confrontation").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let id = |n: &str| s.find_on_battlefield_named(P0, n).unwrap();
    let answer = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(answer(vec![id("a"), id("b"), id("c")]).is_err(), "7 power");
    assert!(answer(vec![id("a"), id("c")]).is_err(), "5 power");
    let s = answer(vec![id("a"), id("b")]).unwrap();
    assert!(s.find_on_battlefield_named(P0, "a").is_some());
    assert!(s.find_on_battlefield_named(P0, "b").is_some());
    assert!(s.find_on_battlefield_named(P0, "c").is_none());
}

/// Rules 603.3d / 601.2c: "its controller chooses target creature one of
/// their opponents controls" (Necrotic Plague): the player the ability
/// names chooses the target, and "their opponents" are that player's.
#[test]
fn another_player_chooses_a_triggered_abilitys_target() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, GOBLIN_BOARDERS])
        .battlefield(P0, &[SERRA_ANGEL])
        .attached(P0, &NECROTIC_PLAGUE, P1, &BEAR_CUB)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { player: P1, .. })),
        "{:?}",
        s.pending
    );
    let bad = apply(
        &s,
        GameAction::ChooseTargets {
            player: P1,
            targets: vec![Target::Object(grizzly)],
        },
        &ApplyFlags::NONE,
    );
    assert!(
        bad.is_err(),
        "not a creature one of P1's opponents controls"
    );
    let s = choose_targets(&s, P1, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    let plague = s.find_on_battlefield(P0, &NECROTIC_PLAGUE).unwrap();
    assert_eq!(s.object(plague).unwrap().attached_to, Some(angel));
}

/// Rules 701.12b / 115.1: "exchange control of target artifact, creature,
/// or land you control and target permanent an opponent controls that
/// shares one of those types with it. If those permanents are exchanged
/// this way, destroy all Auras attached to them" (Gauntlets of Chaos).
#[test]
fn exchange_a_permanent_sharing_one_of_those_types() {
    let types = [CardType::Artifact, CardType::Creature, CardType::Land];
    let first = || ObjectFilter::permanent().with(Predicate::IsTarget(0));
    let sharing: Vec<ObjectFilter> = types
        .iter()
        .map(|t| {
            ObjectFilter::permanent()
                .with_type(*t)
                .shares(SharedQuality::CardType, first().with_type(*t))
        })
        .collect();
    let gauntlets =
        CardDefinition::sorcery(OracleId::new("test-gauntlets"), "Test Gauntlets", "{0}").spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent().any_type(&types).you_control()),
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .opponent_controls()
                        .any_of(sharing),
                ),
            ],
            Effect::seq(vec![
                Effect::ExchangeControl {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                }
                .named("exchanged"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exchanged"),
                        n: 1,
                    },
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent().subtype("Aura").attached_to(
                            ObjectFilter::permanent().any_of(vec![
                                first(),
                                ObjectFilter::permanent().with(Predicate::IsTarget(1)),
                            ]),
                        ),
                    )),
                ),
            ]),
        );
    let s = Scenario::new()
        .card_in_hand(P0, gauntlets)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[FOREST, BEAR_CUB])
        .attached(P0, &PACIFISM, P1, &BEAR_CUB)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let card = s.find_in_hand_named(P0, "Test Gauntlets").unwrap();
    let cast_at = |b| {
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(lions), Target::Object(b)],
            Payment::from_pool(),
        )
    };
    assert!(
        cast_at(forest).is_err(),
        "a land shares no type with a creature"
    );
    let s = resolve_top(&cast_at(bear).unwrap());
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert_eq!(s.object(lions).unwrap().controller, P1);
    assert!(s.find_on_battlefield(P0, &PACIFISM).is_none(), "destroyed");
}

#[test]
fn a_target_of_a_spell_can_be_changed_to_this_creature() {
    // Rule 115.7b: Mizzium Meddler takes Lightning Bolt aimed at a Bear Cub.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 3)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[MIZZIUM_MEDDLER])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &MIZZIUM_MEDDLER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P1, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    let s = option(&s, P1, 1);
    let meddler = s.find_on_battlefield(P1, &MIZZIUM_MEDDLER).unwrap();
    assert_eq!(s.stack[0].targets, vec![Target::Object(meddler)]);
    let s = resolve_top(&s);

    assert_eq!(s.object(meddler).unwrap().damage, 3);
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

#[test]
fn that_player_or_that_planeswalkers_controller() {
    // Rule 115.1: Chandra's Fury at a planeswalker hits the creatures of
    // its controller; at a player, that player's.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 5)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[CHANDRA_NALAAR, BEAR_CUB])
        .hand(P0, &[CHANDRAS_FURY])
        .build();
    let walker = s.find_on_battlefield(P1, &CHANDRA_NALAAR).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &CHANDRAS_FURY,
        vec![Target::Object(walker)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.object(walker).unwrap().counter(&CounterKind::Loyalty), 2);
    assert_eq!(s.object(theirs).unwrap().damage, 1);
    assert_eq!(s.object(mine).unwrap().damage, 0);

    let s = Scenario::new()
        .mana(P0, ManaType::Red, 5)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CHANDRAS_FURY])
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &CHANDRAS_FURY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.object(theirs).unwrap().damage, 1);
}

#[test]
fn protection_doesnt_stop_a_spell_being_targeted_on_the_stack() {
    // Rule 702.16b: protection applies to permanents and players; a
    // creature spell with protection from blue can be countered by a blue
    // spell.
    let s = Scenario::new()
        .hand(P0, &[GREAT_SABLE_STAG, COUNTERSPELL])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &GREAT_SABLE_STAG, vec![], Payment::from_pool());
    let stag = s.stack[0].source_object();
    let counterspell = s.find_in_hand(P0, &COUNTERSPELL).unwrap();
    let s = cast_from(
        &s,
        P0,
        counterspell,
        vec![Target::Object(stag)],
        Payment::from_pool(),
    )
    .expect("the Stag spell has no protection on the stack");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GREAT_SABLE_STAG).is_none());
}

/// A `{0}` sorcery distributing two +1/+1 counters among `spec`.
fn distributor(name: &str, spec: TargetSpec) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}").spell(
        vec![spec],
        Effect::PutCounters {
            on: Objects::EachTarget,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Listings,
        },
    )
}

#[test]
fn up_to_n_divided_targets_may_be_none_but_one_or_more_may_not() {
    // Rules 115.6 / 601.2c-d: "among up to two target creatures" may choose
    // no targets (nothing is divided); "among one or two" needs one.
    let s = Scenario::new()
        .card_in_hand(
            P0,
            distributor(
                "Up To Two",
                TargetSpec::creature().divided_among_up_to(2, 2),
            ),
        )
        .card_in_hand(
            P0,
            distributor(
                "One Or Two",
                TargetSpec::creature().divided_among_at_most(2, 2),
            ),
        )
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let up_to = s.find_in_hand_named(P0, "Up To Two").unwrap();
    let one_or_two = s.find_in_hand_named(P0, "One Or Two").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, up_to, vec![], Payment::default()).is_ok());
    assert!(cast_from(&s, P0, one_or_two, vec![], Payment::default()).is_err());
    // Otherwise every unit is assigned.
    assert!(
        cast_from(
            &s,
            P0,
            up_to,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            up_to,
            vec![Target::Object(bear), Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Rule 601.2d: "distribute up to three +1/+1 counters among any number of
/// target creatures" may leave some of the counters out, gives each target
/// at least one, and never hands out more; the client is told so.
#[test]
fn a_division_of_up_to_the_total_may_leave_some_out() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            distributor(
                "Up To Three Counters",
                TargetSpec::creature().divided_up_to_amount(Amount::Fixed(3)),
            ),
        )
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand_named(P0, "Up To Three Counters").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let options = mtg_engine::queries::target_options(
        &s,
        P0,
        &mtg_engine::queries::TargetQuery {
            source: Some(card),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        (options[0].divide_total, options[0].divide_up_to),
        (Some(3), true)
    );
    let cast = |targets: &[ObjectId]| {
        let targets = targets.iter().copied().map(Target::Object).collect();
        cast_from(&s, P0, card, targets, Payment::default())
    };
    assert!(cast(&[cub, cub, bears, bears]).is_err(), "four of three");
    assert!(cast(&[]).is_ok());
    let counters = |s: &GameState, id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    let two = resolve_top(&cast(&[cub, bears]).unwrap());
    assert_eq!((counters(&two, cub), counters(&two, bears)), (1, 1));
    let three = resolve_top(&cast(&[cub, bears, bears]).unwrap());
    assert_eq!((counters(&three, cub), counters(&three, bears)), (1, 2));
}

/// "When this enters, it deals X damage divided as you choose among any
/// number of target creatures your opponents control, where X is the number
/// of lands you control."
fn land_count_divider() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-land-divider"),
        "Land Divider",
        "{0}",
        &["Dragon"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::creature()
                    .opponent_controls()
                    .divided_amount(Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .you_control(),
                        ),
                        what: Aggregate::Count,
                    }),
            ],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text("test"),
    )
}

/// Rules 601.2d / 603.3d: a triggered ability's divided total defined by
/// its text ("where X is the number of lands you control") is computed as
/// the ability is put on the stack: with three lands, exactly three units.
#[test]
fn a_triggered_divided_total_is_computed_as_it_is_put_on_the_stack() {
    let s = Scenario::new()
        .card_in_hand(P0, land_count_divider())
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand_named(P0, "Land Divider").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let choose = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: targets.into_iter().map(Target::Object).collect(),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(choose(vec![giant, bears]).is_err(), "two of three units");
    assert!(
        choose(vec![giant, giant, bears, bears]).is_err(),
        "four of three units"
    );
    let s = resolve_top(&choose(vec![giant, bears, bears]).unwrap());
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "2 damage"
    );
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

/// Rule 702.174m: "Return target creature ... If the gift was promised,
/// instead return target nonland permanent ...": the replaced target is
/// chosen only if the gift wasn't promised, the other only if it was.
#[test]
fn a_gift_instead_text_swaps_the_target() {
    let spell = CardDefinition::instant(
        OracleId::new("test-gift-instead"),
        "Test Gift Instead",
        "{0}",
    )
    .gift(mtg_engine::mechanics::gift::Gift::Card)
    .spell(
        vec![
            TargetSpec::creature().unless_gift_promised(),
            TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land))
                .if_gift_promised(),
        ],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let relic = CardDefinition::artifact(OracleId::new("test-relic"), "Test Relic", "{1}");
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, relic)
        .library(P1, &[FOREST; 2])
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Test Gift Instead").unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let relic = s.find_on_battlefield_named(P1, "Test Relic").unwrap();
    let gift = Payment {
        additional: vec![AdditionalCost::Gift(P1)],
        ..Payment::default()
    };
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(relic)],
            Payment::default()
        )
        .is_err(),
        "a noncreature permanent needs the gift"
    );
    let n = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Object(cub)], Payment::default()).unwrap(),
    );
    assert!(n.find_in_hand(P1, &BEAR_CUB).is_some());
    let g = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(relic)], gift).unwrap());
    assert!(g.find_in_hand_named(P1, "Test Relic").is_some());
}

/// "Choose two target creatures controlled by the same opponent. Destroy
/// them."
fn same_opponent_spell() -> CardDefinition {
    CardDefinition::sorcery(
        OracleId::new("Test Same Opponent"),
        "Test Same Opponent",
        "{0}",
    )
    .spell(
        vec![
            TargetSpec::creature().opponent_controls(),
            TargetSpec::object(
                ObjectFilter::creature()
                    .opponent_controls()
                    .controlled_by_target_or_its_controller(0),
            ),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::Destroy(Objects::Target(1)),
        ]),
    )
}

/// Rules 601.2c / 115.1: "two target creatures controlled by the same
/// opponent": the second target is described by the first, chosen before
/// it, so creatures of two different opponents can't be chosen together;
/// two of one opponent's can.
#[test]
fn two_targets_controlled_by_the_same_opponent() {
    let p2 = PlayerId(2);
    let s = Scenario::new()
        .players(3)
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(p2, &[SAVANNAH_LIONS])
        .card_in_hand(P0, same_opponent_spell())
        .build();
    let spell = s.find_in_hand_named(P0, "Test Same Opponent").unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(p2, &SAVANNAH_LIONS).unwrap();
    let refused = cast_from(
        &s,
        P0,
        spell,
        vec![Target::Object(cub), Target::Object(lions)],
        Payment::default(),
    );
    assert!(refused.is_err(), "different opponents");
    let s = cast_from(
        &s,
        P0,
        spell,
        vec![Target::Object(cub), Target::Object(bears)],
        Payment::default(),
    )
    .unwrap();
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Rules 115.3 / 400.7 / 608.2b: Badlands Revival ("Return up to one target
/// creature card from your graveyard to the battlefield. Return up to one
/// target permanent card from your graveyard to your hand.") with the same
/// card as both targets: the first instruction moves it, and the second
/// instance of "target" doesn't follow it to the battlefield: that's a new
/// object, so the second instruction does nothing.
#[test]
fn a_second_target_instance_does_not_follow_an_object_the_first_moved() {
    let s = Scenario::new()
        .hand(P0, &[BADLANDS_REVIVAL])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BADLANDS_REVIVAL,
        vec![Target::Object(angel), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_none());
}

/// Rule 601.2c: "two target creatures controlled by the same player"
/// (Incriminate): the second target is described by the first, so two
/// creatures of different players can't be chosen. Rules 608.2b / 608.2h:
/// once the first has left the battlefield, the second is judged against
/// its controller as it last existed, and stays legal.
#[test]
fn targets_controlled_by_the_same_player() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[INCRIMINATE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let incriminate = s.find_in_hand(P0, &INCRIMINATE).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            incriminate,
            vec![Target::Object(cub), Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_from(
        &s,
        P0,
        incriminate,
        vec![Target::Object(cub), Target::Object(grizzly)],
        Payment::from_pool(),
    )
    .unwrap();
    // In response, the first target dies.
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "the remaining target is sacrificed"
    );
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Rules 115.1 / 601.2c / 115.3: "target creature deals 1 damage to each of
/// two target creatures": the damage goes to the targets of the second word
/// only — the first word's creature is dealt none unless the second word
/// also chose it.
#[test]
fn damage_to_each_target_of_a_later_word() {
    let kick = CardDefinition::sorcery(OracleId::new("test-kick"), "Test Kick", "{0}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature()
                .exactly(Amount::Fixed(2))
                .separate_word(),
        ],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::EachTargetFrom(1),
            amount: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .card_in_hand(P0, kick)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Kick").unwrap();
    let cast_at = |second: ObjectId| {
        resolve_top(
            &cast_from(
                &s,
                P0,
                card,
                vec![
                    Target::Object(giant),
                    Target::Object(bears),
                    Target::Object(second),
                ],
                Payment::default(),
            )
            .unwrap(),
        )
    };
    let after = cast_at(lions);
    assert_eq!(after.object(giant).unwrap().damage, 0);
    assert_eq!(after.object(bears).unwrap().damage, 1);
    assert!(after.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    let after = cast_at(giant);
    assert_eq!(
        after.object(giant).unwrap().damage,
        1,
        "chosen by both words"
    );
}

/// Rules 601.2c / 202.3: "any number of target creature cards that each
/// have a different mana value": no two targets share a mana value.
#[test]
fn targets_that_each_have_a_different_mana_value() {
    let spell = CardDefinition::sorcery(OracleId::new("test-awakening"), "Test Awakening", "{0}")
        .spell(
            vec![
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_control()
                        .with_type(CardType::Creature),
                )
                .any_number()
                .together(Together::DifferentManaValues),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES])
        .build();
    let card = s.find_in_hand_named(P0, "Test Awakening").unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let two = |a, b| vec![Target::Object(a), Target::Object(b)];
    assert!(
        cast_from(&s, P0, card, two(bears, cub), Payment::default()).is_err(),
        "both have mana value 2"
    );
    let s = resolve_top(&cast_from(&s, P0, card, two(bears, elves), Payment::default()).unwrap());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
}

/// Rules 115.1 / 202.3 / 608.2h: "target creature with mana value less than
/// or equal to the number of cards in its controller's graveyard": the
/// number is counted for each candidate, in its own controller's
/// graveyard, as the target is chosen and again as the spell resolves.
#[test]
fn a_targets_bound_counted_in_its_controllers_graveyard() {
    let loch = CardDefinition::instant(OracleId::new("test-loch"), "Loch", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().max_mana_value_amount(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ItsController),
                ),
                what: Aggregate::Count,
            }),
        )],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, loch)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P1, &[FOREST, FOREST])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let id = OracleId::new("test-loch");
    assert!(
        try_cast(&s, P0, &id, vec![Target::Object(mine)], Payment::default()).is_err(),
        "nothing in its controller's (P0's) graveyard"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &id,
        vec![Target::Object(theirs)],
        Payment::default(),
    ));
    assert!(
        s.object(theirs).is_none(),
        "two cards in P1's graveyard: destroyed"
    );
}

/// Rules 115.3 / 601.2c: "any target and ... any other target": the second
/// must be a different object or player than the first, a player included.
#[test]
fn any_other_target_differs_from_the_first_even_a_player() {
    let welcome = CardDefinition::instant(OracleId::new("test-welcome"), "Test Welcome", "{0}")
        .spell(
            vec![
                TargetSpec::any_target(),
                TargetSpec::any_target().different_from_target(0),
            ],
            Effect::seq(vec![Effect::damage(5, 0), Effect::damage(3, 1)]),
        );
    let s = Scenario::new()
        .card_in_hand(P0, welcome)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand_named(P0, "Test Welcome").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cast = |targets: Vec<Target>| cast_from(&s, P0, card, targets, Payment::from_pool());
    assert!(cast(vec![Target::Player(P1), Target::Player(P1)]).is_err());
    assert!(cast(vec![Target::Object(bears), Target::Object(bears)]).is_err());
    let s = resolve_top(&cast(vec![Target::Player(P1), Target::Object(bears)]).unwrap());
    assert_eq!(s.player(P1).life, 15);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Rules 601.2c / 110.4: "two target permanents that share a permanent
/// type" (Role Reversal): a kindred artifact and a kindred enchantment share
/// a card type (kindred) but no permanent type.
#[test]
fn targets_that_share_a_permanent_type() {
    let reversal = || {
        CardDefinition::instant(OracleId::new("test-reversal"), "Reversal", "{0}").spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent())
                    .together(Together::Share(SharedQuality::PermanentType)),
                TargetSpec::object(ObjectFilter::permanent()),
            ],
            Effect::Tap(Objects::EachTarget),
        )
    };
    let board = || {
        Scenario::new()
            .permanent(
                P0,
                CardDefinition::artifact(OracleId::new("kin-relic"), "kin-relic", "{1}")
                    .also_type(CardType::Kindred),
            )
            .permanent(
                P1,
                CardDefinition::enchantment(OracleId::new("kin-aura"), "kin-aura", "{1}")
                    .also_type(CardType::Kindred),
            )
            .permanent(
                P1,
                CardDefinition::artifact(OracleId::new("relic"), "relic", "{1}"),
            )
    };
    let pick = |a: &'static str, pa: PlayerId, b: &'static str, pb: PlayerId| {
        move |s: &GameState| {
            vec![
                Target::Object(s.find_on_battlefield_named(pa, a).unwrap()),
                Target::Object(s.find_on_battlefield_named(pb, b).unwrap()),
            ]
        }
    };
    assert!(cast_inline(board(), reversal(), pick("kin-relic", P0, "relic", P1)).is_ok());
    assert!(cast_inline(board(), reversal(), pick("kin-relic", P0, "kin-aura", P1)).is_err());
}

/// Rules 205.3i / 305.6: "a basic land card that doesn't share a land type
/// with a land you control".
#[test]
fn cards_that_dont_share_a_land_type() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .build();
    let filter = ObjectFilter::basic_land_card_in_library().with(Predicate::Not(Box::new(
        Predicate::Shares {
            quality: SharedQuality::LandType,
            with: Box::new(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            same_controller: false,
            with_each: false,
        },
    )));
    let mut names: Vec<String> = s
        .objects_matching(&filter, P0, None)
        .into_iter()
        .map(|id| s.object(id).unwrap().card.name.clone())
        .collect();
    names.sort();
    assert_eq!(names, vec!["Island".to_string(), "Plains".to_string()]);
}

/// Rules 508.1b / 702.5d: "creatures attacking enchanted player have
/// trample", on an Aura that enchants a player.
#[test]
fn creatures_attacking_the_enchanted_player() {
    let curse = CardDefinition::aura_enchanting_player(
        OracleId::new("test-curse"),
        "Test Curse",
        "{0}",
        ControllerFilter::Any,
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().attacking_player(ControllerFilter::EnchantedPlayer),
        Keyword::Trample,
    ));
    let s = Scenario::new()
        .card_in_hand(P0, curse)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand_named(P0, "Test Curse").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Trample), "not attacking");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    assert!(s.has_keyword(bears, Keyword::Trample));
}

#[test]
fn curses_attached_to_the_enchanted_player_and_players_other_than_that_player() {
    // Rule 702.5d: an Aura with enchant player is attached to a player;
    // "Curses attached to that player" counts them, and "target players
    // other than that player" can't target the enchanted player.
    let curse = |id: &'static str, name: &'static str| {
        CardDefinition::aura_enchanting_player(
            OracleId::new(id),
            name,
            "{0}",
            ControllerFilter::Any,
        )
        .with_subtypes(&["Aura", "Curse"])
    };
    let counting = curse("test-curse-counting", "Counting Curse").with_ability(Ability::triggered(
        Trigger::step_begins_of(Step::Upkeep, PlayerRef::EnchantedPlayer),
        vec![
            TargetSpec::with_filter(TargetFilter::Player(
                ControllerFilter::OtherThanEnchantedPlayer,
            ))
            .any_number(),
        ],
        Effect::GainLife {
            player: PlayerRef::EachTargetPlayer,
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().subtype("Curse").with(
                    Predicate::AttachedToPlayer(ControllerFilter::EnchantedPlayer),
                )),
                what: Aggregate::Count,
            },
        },
    ));
    let mut s = Scenario::new()
        .card_in_hand(P0, counting)
        .card_in_hand(P0, curse("test-curse-plain", "Plain Curse"))
        .card_in_hand(P0, curse("test-curse-other", "Other Curse"))
        .build();
    for (name, who) in [
        ("Counting Curse", P1),
        ("Plain Curse", P1),
        ("Other Curse", P0),
    ] {
        let card = s.find_in_hand_named(P0, name).unwrap();
        s = resolve_top(
            &cast_from(&s, P0, card, vec![Target::Player(who)], Payment::default()).unwrap(),
        );
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.active_player, P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P1)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "the enchanted player isn't a player other than that player"
    );
    let life = s.player(P0).life;
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!(s.player(P0).life, life + 2, "two Curses attached to P1");
}

/// Rule 608.2b (Fiery Annihilation's ruling: if the target creature is an
/// illegal target as the spell resolves, the target Equipment won't be
/// exiled): "target Equipment attached to that creature" needs
/// information about the creature target; once that target is illegal,
/// the Equipment target is too.
#[test]
fn a_target_attached_to_an_illegal_target_is_illegal() {
    let annihilate = CardDefinition::instant(OracleId::new("test-annihilate"), "Annihilate", "{0}")
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::creature().tapped(false)),
                TargetSpec::object(ObjectFilter::permanent().subtype("Equipment"))
                    .optional()
                    .attached_to_target(0),
            ],
            Effect::seq(vec![
                Effect::damage(1, 0),
                Effect::exile(Objects::Target(1)),
            ]),
        );
    let tapper = CardDefinition::artifact(OracleId::new("test-tapper"), "Tapper", "{0}")
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        ));
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P1, &FIRESHRIEKER, P1, &HILL_GIANT)
        .permanent(P0, tapper)
        .card_in_hand(P0, annihilate)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let shrieker = s.find_on_battlefield(P1, &FIRESHRIEKER).unwrap();
    let tapper = s.find_on_battlefield_named(P0, "Tapper").unwrap();
    let card = s.find_in_hand_named(P0, "Annihilate").unwrap();
    let targets = vec![Target::Object(giant), Target::Object(shrieker)];
    let cast = cast_from(&s, P0, card, targets, Payment::from_pool()).unwrap();
    // Unanswered, the Equipment is exiled.
    let s1 = resolve_top(&cast);
    assert!(s1.object(shrieker).is_none(), "exiled");
    // The creature tapped in response: neither target is legal.
    let s2 = activate(
        &cast,
        P0,
        tapper,
        0,
        vec![Target::Object(giant)],
        Payment::default(),
    )
    .unwrap();
    let s2 = resolve_top(&resolve_top(&s2));
    assert!(s2.object(shrieker).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s2.object(giant).unwrap().damage, 0);
}

/// Rules 608.2b / 601.2c: "X damage divided evenly among any number of
/// targets" counts only the targets still legal as the spell resolves
/// (Fireball's ruling): the creature returned to hand isn't counted, so the
/// other target is dealt all 4.
#[test]
fn a_division_among_targets_counts_only_the_legal_ones() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[FIREBALL, UNSUMMON])
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_x(
        &s,
        P0,
        &FIREBALL,
        vec![Target::Object(bears), Target::Object(giant)],
        4,
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "4 damage to the Hill Giant, the only legal target"
    );
}

/// Rules 115.9b / 115.1d: "target spell or ability that targets you or a
/// creature you control": an ability on the stack qualifies by its targets
/// as they are now — one targeting your creature or you, not one targeting
/// the opponent's creature; a spell likewise.
#[test]
fn rule_115_9b_a_target_ability_that_targets_you_or_your_creature() {
    let pinger = CardDefinition::artifact(OracleId::new("test-pinger-rod"), "Test Rod", "{0}")
        .with_ability(
            Ability::activated(vec![], vec![TargetSpec::any_target()], Effect::damage(1, 0))
                .with_text("Test Rod deals 1 damage to any target."),
        );
    let warden = CardDefinition::artifact(OracleId::new("test-warden"), "Test Warden", "{0}")
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::spell_or_ability_that_targets(
                    Some(ObjectFilter::creature().you_control()),
                    Some(ControllerFilter::You),
                )],
                Effect::counter(0),
            )
            .with_text("Sacrifice this: Counter target spell or ability that targets you or a creature you control."),
        );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, warden)
        .permanent(P1, pinger)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let rod = s.find_on_battlefield_named(P1, "Test Rod").unwrap();
    let warden = s.find_on_battlefield_named(P0, "Test Warden").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let on_stack = |t: Target| {
        let s = activate(&s, P1, rod, 0, vec![t], Payment::default()).unwrap();
        let s = act(&s, GameAction::pass(P1));
        let ability = s.stack.last().unwrap().ability_id.unwrap();
        (s, ability)
    };
    for (t, legal) in [
        (Target::Object(bears), true),
        (Target::Player(P0), true),
        (Target::Object(elves), false),
        (Target::Player(P1), false),
    ] {
        let (s, ability) = on_stack(t);
        let r = activate(
            &s,
            P0,
            warden,
            0,
            vec![Target::Object(ability)],
            Payment::default(),
        );
        assert_eq!(r.is_ok(), legal, "{t:?}");
        if legal {
            let s = resolve_top(&r.unwrap());
            assert!(s.stack.is_empty(), "countered");
            assert_eq!(s.player(P0).life, 20);
        }
    }
}

/// Rules 608.2h / 120.1 / 700.1: "target permanent controlled by a player
/// who was dealt combat damage by three or more Pirates this turn": a
/// count made for each object judged, about its controller; the Pirates
/// are judged as they dealt the damage.
#[test]
fn rule_608_2h_a_permanent_controlled_by_a_player_dealt_damage_by_three_pirates() {
    let pirate = |n: &str| CardDefinition::creature(OracleId::new(n), n, "{0}", &["Pirate"], 1, 1);
    let three_pirates = ObjectFilter::permanent().amount_for_it_at_least(
        Amount::CountDistinct {
            event: EventFilter::player_dealt_damage(Who::Any, Some(true))
                .source(ObjectFilter::creature().subtype("Pirate"))
                .with(EventPredicate::PlayerIs(PlayerRef::ItsController)),
            window: Window::ThisTurn,
            role: EventRole::Source,
        },
        3,
    );
    let grab = CardDefinition::instant(OracleId::new("test-grab"), "Test Grab", "{0}").spell(
        vec![TargetSpec::object(three_pirates)],
        Effect::Tap(Objects::Target(0)),
    );
    for pirates in [3usize, 2] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[LLANOWAR_ELVES])
            .card_in_hand(P0, grab.clone());
        for i in 0..pirates {
            sc = sc.permanent(P0, pirate(&format!("Test Pirate {i}")));
        }
        let s = sc.build();
        let attackers: Vec<ObjectId> = s
            .battlefield
            .iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().controller == P0)
            .collect();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &attackers, P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
        });
        assert_eq!(s.player(P1).life, 20 - 2 - pirates as i32);
        let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
        let card = s.find_in_hand_named(P0, "Test Grab").unwrap();
        let r = cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(elves)],
            Payment::default(),
        );
        assert_eq!(r.is_ok(), pirates >= 3, "{pirates} Pirates");
        // P0 was dealt no damage: their own permanents don't qualify.
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert!(
            cast_from(
                &s,
                P0,
                card,
                vec![Target::Object(bears)],
                Payment::default()
            )
            .is_err()
        );
    }
}

/// Rules 115.1 / 707.10e / 603.4: "whenever you cast an instant or sorcery
/// spell that targets only this creature, if you control one or more other
/// creatures that spell could target, choose one of those creatures. Copy
/// that spell. The copy targets the chosen creature": a creature with
/// shroud isn't one the spell could target, so with only it there's no
/// trigger; with a creature it could target, the copy targets that one.
#[test]
fn rule_707_10e_other_creatures_that_spell_could_target() {
    let could_target = || {
        ObjectFilter::creature()
            .you_control()
            .other()
            .could_be_targeted_by(
                ObjectFilter::in_zone(FilterZone::Stack).with(Predicate::Is(Objects::Triggering)),
            )
    };
    let splitter = CardDefinition::creature(
        OracleId::new("test-splitter"),
        "Test Splitter",
        "{0}",
        &["Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .targets_only(ObjectFilter::attached_self()),
            ),
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(could_target()),
                    what: Aggregate::Count,
                },
                n: 1,
            },
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(PlayerRef::Controller, could_target(), 1).named("chosen"),
                Effect::copy_spell_targeting(Objects::Triggering, Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever you cast an instant or sorcery spell that targets only this creature, copy it."),
    );
    let hidden = CardDefinition::creature(
        OracleId::new("test-hidden"),
        "Test Hidden",
        "{0}",
        &[],
        1,
        1,
    )
    .with_keywords(&[Keyword::Shroud]);
    let tap = CardDefinition::instant(OracleId::new("test-tap"), "Test Tap", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Tap(Objects::Target(0)),
    );
    // Only a shrouded creature: no trigger.
    let s = Scenario::new()
        .permanent(P0, splitter.clone())
        .permanent(P0, hidden.clone())
        .card_in_hand(P0, tap.clone())
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Splitter").unwrap();
    let card = s.find_in_hand_named(P0, "Test Tap").unwrap();
    let after = cast_from(&s, P0, card, vec![Target::Object(me)], Payment::default()).unwrap();
    assert_eq!(after.stack.len(), 1, "no other creature it could target");
    // With bears too: the copy targets the bears.
    let s = Scenario::new()
        .permanent(P0, splitter)
        .permanent(P0, hidden)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, tap)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Splitter").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Tap").unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Object(me)], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2, "the trigger");
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![bears]);
    }
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(me).unwrap().tapped);
}

/// "Return up to two target creatures your opponents control to their
/// owners' hands. Target player draws two cards."
fn roiling() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-roiling"), "Test Roiling", "{0}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().opponent_controls())
                .up_to(Amount::Fixed(2)),
            TargetSpec::player(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::ReturnToHand(Objects::Target(1)),
            Effect::DrawCards {
                player: PlayerRef::Target(2),
                count: Amount::Fixed(2),
            },
        ]),
    )
}

/// Rules 115.1 / 601.2c / 115.3: "up to two target creatures ... Target
/// player ...": the "up to two" takes two places, either left unchosen
/// (`Target::Unchosen`), and the player target follows them; the two
/// creatures must differ.
#[test]
fn rule_601_2c_a_target_after_an_up_to_n_target() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .card_in_hand(P0, roiling())
        .library(P0, &[FOREST, FOREST])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Roiling").unwrap();
    let cast_with = |targets: Vec<Target>| cast_from(&s, P0, card, targets, Payment::from_pool());
    let both = resolve_top(
        &cast_with(vec![
            Target::Object(bears),
            Target::Object(lions),
            Target::Player(P0),
        ])
        .unwrap(),
    );
    assert_eq!(both.player(P1).hand.len(), 2);
    assert_eq!(both.player(P0).hand.len(), 2);
    let one = resolve_top(
        &cast_with(vec![
            Target::Object(bears),
            Target::Unchosen,
            Target::Player(P0),
        ])
        .unwrap(),
    );
    assert_eq!(one.player(P1).hand.len(), 1);
    assert_eq!(one.player(P0).hand.len(), 2);
    let none = resolve_top(
        &cast_with(vec![Target::Unchosen, Target::Unchosen, Target::Player(P0)]).unwrap(),
    );
    assert_eq!(none.player(P0).hand.len(), 2);
    assert!(
        cast_with(vec![
            Target::Object(bears),
            Target::Object(bears),
            Target::Player(P0)
        ])
        .is_err()
    );
    assert!(cast_with(vec![Target::Object(bears), Target::Object(lions)]).is_err());
}

// ----- targets chosen at random (115.1, 601.2c, 602.2b, 603.3d) --------------

/// "{T}: This creature deals 2 damage to any target chosen at random."
fn test_pilot() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-random-pilot"),
        "Test Random Pilot",
        "{1}{R}",
        &["Goblin"],
        0,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target().at_random()],
            Effect::damage(2, 0),
        )
        .with_text("{T}: This creature deals 2 damage to any target chosen at random."),
    )
}

/// Rules 602.2b / 601.2c: an ability whose target is "chosen at random"
/// is activated naming no target; the engine picks one among the legal
/// targets (here the only creature is the pilot itself, but players are
/// legal too), the same for the same game state.
#[test]
fn rule_602_2b_a_target_chosen_at_random_is_picked_by_the_game() {
    let s = Scenario::new().permanent(P0, test_pilot()).build();
    let pilot = s
        .find_on_battlefield_named(P0, "Test Random Pilot")
        .unwrap();
    assert!(
        activate(
            &s,
            P0,
            pilot,
            0,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err(),
        "the player doesn't choose it"
    );
    let a = activate(&s, P0, pilot, 0, vec![], Payment::default()).unwrap();
    let b = activate(&s, P0, pilot, 0, vec![], Payment::default()).unwrap();
    let chosen = a.stack.last().unwrap().targets.clone();
    assert_eq!(chosen.len(), 1);
    assert_eq!(chosen, b.stack.last().unwrap().targets, "deterministic");
    assert!(
        [
            Target::Player(P0),
            Target::Player(P1),
            Target::Object(pilot)
        ]
        .contains(&chosen[0])
    );
}

/// Rule 115.1 with the random choice: over many seeds every legal target
/// gets picked, and only legal ones.
#[test]
fn rule_115_1_random_targets_range_over_the_legal_ones() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .permanent(P0, test_pilot())
            .build();
        let pilot = s
            .find_on_battlefield_named(P0, "Test Random Pilot")
            .unwrap();
        let a = activate(&s, P0, pilot, 0, vec![], Payment::default()).unwrap();
        seen.insert(format!("{:?}", a.stack.last().unwrap().targets[0]));
    }
    assert_eq!(seen.len(), 3, "{seen:?}");
}

/// Rule 603.3d: a triggered ability's target chosen at random is picked as
/// it's put on the stack, with no decision.
#[test]
fn rule_603_3d_a_triggered_abilitys_random_target_needs_no_decision() {
    let giant = CardDefinition::creature(
        OracleId::new("test-random-giant"),
        "Test Random Giant",
        "{4}{R}",
        &["Giant"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::attached_self()),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls()).at_random()],
            Effect::damage(4, 0),
        )
        .with_text("When this creature enters, it deals 4 damage to target creature an opponent controls chosen at random."),
    );
    let s = Scenario::new()
        .card_in_hand(P0, giant)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Test Random Giant").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.stack.last().unwrap().targets, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

// ----- a player target with a condition (115.1, 601.2c, 608.2b) ------------

/// "{B}{R}: Target player who lost life this turn loses 1 life."
fn test_guildmage() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-lost-life-mage"),
        "Test Lost Life Mage",
        "{B}{R}",
        &["Human"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{B}{R}").unwrap())],
            vec![TargetSpec::player_who(Condition::Happened {
                event: EventFilter::new(EventKind::LifeLost)
                    .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                window: Window::ThisTurn,
            })],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{B}{R}: Target player who lost life this turn loses 1 life."),
    )
}

/// Rules 115.1 / 601.2c: "target player who lost life this turn": only a
/// player for whom the condition holds can be chosen.
#[test]
fn rule_601_2c_target_player_who_lost_life_this_turn() {
    let s = Scenario::new()
        .permanent(P0, test_guildmage())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let mage = s
        .find_on_battlefield_named(P0, "Test Lost Life Mage")
        .unwrap();
    assert!(
        activate(
            &s,
            P0,
            mage,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "P1 hasn't lost life this turn"
    );
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert!(
        activate(
            &s,
            P0,
            mage,
            0,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "P0 hasn't"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 16);
}

/// "Exile target artifact or enchantment. If you cast this spell during
/// your main phase, you may exile up to one other target artifact or
/// enchantment." (Return to Dust's shape) for {0}.
fn return_to_dust() -> CardDefinition {
    let main = Condition::All(vec![
        Condition::YourTurn,
        Condition::Any(vec![
            Condition::DuringStep(Step::PrecombatMain),
            Condition::DuringStep(Step::PostcombatMain),
        ]),
    ]);
    let artifact_or_enchantment =
        || ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]);
    CardDefinition::instant(OracleId::new("test-dust"), "Dust", "{0}").spell(
        vec![
            TargetSpec::object(artifact_or_enchantment()),
            TargetSpec::object(artifact_or_enchantment())
                .optional()
                .if_cast(main.clone()),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::exile(Objects::Target(1)),
        ]),
    )
}

/// Rule 601.2c: a target chosen only if the spell is cast during your main
/// phase: then two may be exiled; on the opponent's turn, only one target
/// may be chosen, and the target query offers only one.
#[test]
fn rule_601_2c_target_chosen_only_if_cast_during_your_main_phase() {
    let position = |active: PlayerId, step: Step| {
        Scenario::new()
            .card_in_hand(P0, return_to_dust())
            .battlefield(P1, &[ORNITHOPTER, ORNITHOPTER])
            .active_player(active)
            .step(step)
            .build()
    };
    let s = position(P0, Step::PrecombatMain);
    let birds = s.find_all_on_battlefield(P1, &ORNITHOPTER);
    let dust = s.find_in_hand_named(P0, "Dust").unwrap();
    let both = vec![Target::Object(birds[0]), Target::Object(birds[1])];
    let s2 = resolve_top(&cast_from(&s, P0, dust, both.clone(), Payment::default()).unwrap());
    assert!(s2.find_on_battlefield(P1, &ORNITHOPTER).is_none());

    let mut s = position(P1, Step::Upkeep);
    s.priority = Some(P0);
    assert!(cast_from(&s, P0, dust, both, Payment::default()).is_err());
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            dust,
            vec![Target::Object(birds[0])],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.find_all_on_battlefield(P1, &ORNITHOPTER).len(), 1);
}

/// Rules 601.2c / 205.3m: "choose two target creatures that share no
/// creature types" (Rivals' Duel): two Elves can't be chosen together; an
/// Elf and a Goblin can, and they fight; a changeling shares a type with
/// each.
#[test]
fn rule_205_3m_two_targets_that_share_no_creature_type() {
    let duel = CardDefinition::sorcery(OracleId::new("test-duel"), "Test Duel", "{0}").spell(
        vec![
            TargetSpec::creature()
                .exactly(Amount::Fixed(2))
                .together(Together::ShareNo(SharedQuality::CreatureType)),
        ],
        Effect::Fight {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    );
    let elf =
        |name: &str| CardDefinition::creature(OracleId::new(name), name, "{0}", &["Elf"], 2, 2);
    let goblin = CardDefinition::creature(
        OracleId::new("test-goblin"),
        "Test Goblin",
        "{0}",
        &["Goblin"],
        3,
        3,
    );
    let shifter = CardDefinition::creature(
        OracleId::new("test-shifter"),
        "Test Shifter",
        "{0}",
        &["Shapeshifter"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Changeling]);
    let s = Scenario::new()
        .permanent(P0, elf("Test Elf A"))
        .permanent(P1, elf("Test Elf B"))
        .permanent(P1, goblin)
        .permanent(P1, shifter)
        .card_in_hand(P0, duel)
        .build();
    let card = s.find_in_hand_named(P0, "Test Duel").unwrap();
    let id = |n: &str| {
        Target::Object(
            s.find_on_battlefield_named(P0, n)
                .or_else(|| s.find_on_battlefield_named(P1, n))
                .unwrap(),
        )
    };
    let try_cast = |targets: Vec<Target>| cast_from(&s, P0, card, targets, Payment::default());
    assert!(try_cast(vec![id("Test Elf A"), id("Test Elf B")]).is_err());
    assert!(try_cast(vec![id("Test Shifter"), id("Test Goblin")]).is_err());
    let s = resolve_top(&try_cast(vec![id("Test Elf A"), id("Test Goblin")]).unwrap());
    assert!(
        s.find_on_battlefield_named(P0, "Test Elf A").is_none(),
        "they fought"
    );
}

/// Rules 601.2c / 202.3: a later target's filter compares with a target
/// chosen earlier ("target nonland permanent you control and target nonland
/// permanent an opponent controls with equal or lesser mana value", Puca's
/// Mischief): the opponent's Hill Giant (4) can't be chosen against Grizzly
/// Bears (2); Bear Cub (2, equal) can.
#[test]
fn rule_601_2c_a_target_compares_mana_value_with_an_earlier_target() {
    let swap = || {
        CardDefinition::sorcery(OracleId::new("test-swap"), "Test Swap", "{0}").spell(
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .not_type(CardType::Land)
                        .you_control(),
                ),
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .not_type(CardType::Land)
                        .opponent_controls()
                        .max_mana_value_amount(Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::ManaValue,
                        }),
                ),
            ],
            Effect::Destroy(Objects::Target(1)),
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .card_in_hand(P0, swap())
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Swap").unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears), Target::Object(giant)],
            Payment::default()
        )
        .is_err(),
        "Hill Giant's mana value is greater than Grizzly Bears'"
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears), Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(cub).is_none());
    assert!(s.object(giant).is_some());
}

/// "Gain control of target spell. You may choose new targets for it."
fn test_commandeer() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-commandeer"), "Test Commandeer", "{0}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            Effect::ChangeAnyTargetsOfTarget {
                target: Objects::Target(0),
            },
        ]),
    )
}

/// P0 casts `spell` (with `targets`); P1 casts Test Commandeer on it.
fn commandeered(sc: Scenario, spell: &OracleId, targets: Vec<Target>) -> GameState {
    let s = sc
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .hand(P0, std::slice::from_ref(spell))
        .card_in_hand(P1, test_commandeer())
        .build();
    let s = cast(&s, P0, spell, targets, Payment::from_pool());
    let id = s.stack[0].source_object();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let card = s.find_in_hand_named(P1, "Test Commandeer").unwrap();
    resolve_top(&cast_from(&s, P1, card, vec![Target::Object(id)], Payment::default()).unwrap())
}

/// Rules 110.2b / 608.3a: a player who gains control of a permanent spell
/// controls it as it resolves, so the permanent enters under their control;
/// its owner stays its owner.
#[test]
fn rule_608_3a_a_permanent_spell_whose_control_changed() {
    let s = commandeered(Scenario::new(), &GRIZZLY_BEARS, vec![]);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.stack[0].controller, P1);
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).expect("P1's");
    assert_eq!(s.object(bears).unwrap().owner, P0);
}

/// Rules 108.4 / 115.7d / 608.2: the new controller of an instant may
/// choose new targets for it and it resolves for them; then it goes to its
/// owner's graveyard (Commandeer ruling).
#[test]
fn rule_115_7d_new_targets_for_a_spell_whose_control_changed() {
    let s = commandeered(Scenario::new(), &LAVA_SPIKE, vec![Target::Player(P1)]);
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::NewTargets { .. },
            ..
        })
    ));
    let s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    assert_eq!(s.stack[0].controller, P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P0, &LAVA_SPIKE).is_some());
}

/// "It deals 1 damage to target creature and 1 damage to target player."
fn test_pair() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-pair"), "Test Pair", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::player()],
        Effect::seq(vec![Effect::damage(1, 0), Effect::damage(1, 1)]),
    )
}

/// "Change the targets of target spell."
fn test_flecto() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-flecto"), "Test Flecto", "{0}").spell(
        vec![TargetSpec::spell()],
        Effect::ChangeTheTargetsOfTarget { target: 0 },
    )
}

/// P0 casts Test Pair at P1's Bear Cub and P1, then Test Flecto on it.
fn pair_then_flecto(creatures: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P1, creatures)
        .card_in_hand(P0, test_pair())
        .card_in_hand(P0, test_flecto())
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let pair = s.find_in_hand_named(P0, "Test Pair").unwrap();
    let s = cast_from(
        &s,
        P0,
        pair,
        vec![Target::Object(cub), Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let spell = s.stack[0].source_object();
    let card = s.find_in_hand_named(P0, "Test Flecto").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(spell)],
            Payment::default(),
        )
        .unwrap(),
    );
    (s, cub)
}

/// Rule 115.7a: "change the targets": every target changes to another
/// legal one; changing only some of them is refused.
#[test]
fn rule_115_7a_change_the_targets_changes_all_of_them() {
    let (s, cub) = pair_then_flecto(&[BEAR_CUB, SAVANNAH_LIONS]);
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions), Target::Player(P1)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "the player target must change too"
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(lions), Target::Player(P0)],
    ));
    assert!(s.object(lions).is_none(), "Savannah Lions took 1");
    assert_eq!(s.object(cub).unwrap().damage, 0);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 20);
}

/// Rule 115.7a: "if all the targets aren't changed to other legal targets,
/// none of them are changed": with no other creature, nothing changes and
/// nothing is asked.
#[test]
fn rule_115_7a_none_change_unless_all_can() {
    let (s, cub) = pair_then_flecto(&[BEAR_CUB]);
    assert!(s.pending.is_none());
    let s = resolve_top(&s);
    assert!(s.object(cub).unwrap().damage == 1);
    assert_eq!(s.player(P1).life, 19);
}

/// Rule 115.1d: "target activated ability": an activated ability on the
/// stack is a legal target, a triggered one isn't.
#[test]
fn rule_115_1d_target_activated_ability() {
    let pinger = CardDefinition::creature(
        OracleId::new("test-pinger"),
        "Test Pinger",
        "{0}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::when_enters(Effect::draw(1)).with_text("enters"))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("ping"),
    );
    let stifle = CardDefinition::instant(OracleId::new("test-stifle"), "Test Stifle", "{0}").spell(
        vec![TargetSpec::with_filter(
            TargetFilter::stack_ability(ControllerFilter::Any).activated_only(),
        )],
        Effect::counter(0),
    );
    let s = Scenario::new()
        .permanent(P0, pinger.clone())
        .card_in_hand(P0, pinger)
        .card_in_hand(P1, stifle)
        .library(P0, &[FOREST, FOREST])
        .build();
    let on_bf = s.find_on_battlefield_named(P0, "Test Pinger").unwrap();
    let card = s.find_in_hand_named(P0, "Test Pinger").unwrap();
    // The enters trigger of the one cast, and the ping on top of it.
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let trigger = s.stack[0].ability_id.unwrap();
    let s = activate(
        &s,
        P0,
        on_bf,
        1,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let ping = s.stack[1].ability_id.unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let stifle = OracleId::new("test-stifle");
    assert!(
        try_cast(
            &s,
            P1,
            &stifle,
            vec![Target::Object(trigger)],
            Payment::default()
        )
        .is_err(),
        "a triggered ability isn't an activated one"
    );
    let s = resolve_top(&cast(
        &s,
        P1,
        &stifle,
        vec![Target::Object(ping)],
        Payment::default(),
    ));
    assert_eq!(s.stack.len(), 1, "the ping was countered");
    assert_eq!(s.player(P1).life, 20);
}

/// "Multikicker {1}. Choose any target, then choose another target for
/// each time this spell was kicked. It deals 1 damage to each of them."
/// (Comet Storm's shape).
fn storm_card() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-storm"), "Storm", "{0}")
        .with_ability(Ability::multikicker("{0}"))
        .spell(
            vec![
                TargetSpec::any_target(),
                TargetSpec::any_target()
                    .exactly(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::TimesKicked,
                    })
                    .different_from_target(0),
            ],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Fixed(1),
            },
        )
}

/// Rules 601.2c / 702.33d: a number of targets that depends on how many
/// times the spell was kicked, known as the targets are chosen (the
/// kicker is announced first, 601.2b): one more target per kick, exactly.
#[test]
fn rule_601_2c_number_of_targets_set_by_times_kicked() {
    let s = Scenario::new()
        .card_in_hand(P0, storm_card())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let storm = s.find_in_hand_named(P0, "Storm").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let kicked = |n: u32| Payment {
        additional: vec![AdditionalCost::Kicker { times: n }],
        ..Payment::default()
    };
    let two = vec![Target::Player(P1), Target::Object(bears)];
    assert!(cast_from(&s, P0, storm, two.clone(), Payment::default()).is_err());
    assert!(cast_from(&s, P0, storm, vec![Target::Player(P1)], kicked(1)).is_err());
    let s2 = resolve_top(&cast_from(&s, P0, storm, two, kicked(1)).unwrap());
    assert_eq!(s2.player(P1).life, 19);
    assert_eq!(s2.object(bears).unwrap().damage, 1);
    let s3 = resolve_top(
        &cast_from(&s, P0, storm, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(s3.player(P1).life, 19);
    // Kicked twice: three targets.
    let s = Scenario::new()
        .card_in_hand(P0, storm_card())
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let storm = s.find_in_hand_named(P0, "Storm").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let three = vec![
        Target::Player(P1),
        Target::Object(bears),
        Target::Object(cub),
    ];
    assert!(cast_from(&s, P0, storm, three, kicked(2)).is_ok());
}

/// "Gain control of target creature of an opponent's choice they
/// control." (Evangelize's shape).
fn evangel_card() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-evangel"), "Evangel", "{0}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().opponent_controls())
                .of_an_opponents_choice(),
        ],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    )
}

/// "{0}: Tap target creature you control and destroy target creature of an
/// opponent's choice they control." (Arena's shape, two targets).
fn arena_card() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-arena"), "Pit", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(ObjectFilter::creature().opponent_controls())
                    .of_an_opponents_choice(),
            ],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::Destroy(Objects::Target(1)),
            ]),
        )
        .with_text("{0}: Tap target creature you control and destroy target creature of an opponent's choice they control."),
    )
}

/// Rules 601.2c / 602.2b: "target creature of an opponent's choice": the
/// caster's action leaves that target out (naming it is refused), and the
/// opponent chooses it among the legal ones as the spell is cast or the
/// ability activated (`Decision::ChooseTargetOfOpponentsChoice`); with one
/// legal choice there's nothing to choose.
#[test]
fn rule_601_2c_a_target_of_an_opponents_choice() {
    let s = Scenario::new()
        .card_in_hand(P0, evangel_card())
        .permanent(P0, arena_card())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES, BEAR_CUB])
        .build();
    let evangel = s.find_in_hand_named(P0, "Evangel").unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            evangel,
            vec![Target::Object(elves)],
            Payment::default()
        )
        .is_err()
    );
    let asked = cast_from(&s, P0, evangel, vec![], Payment::default()).unwrap();
    let Some(Decision::ChooseTargetOfOpponentsChoice {
        player, candidates, ..
    }) = &asked.pending
    else {
        panic!("{:?}", asked.pending);
    };
    assert_eq!(*player, P1);
    assert_eq!(candidates.len(), 2);
    let pick = candidates
        .iter()
        .position(|t| *t == Target::Object(cub))
        .unwrap();
    assert!(mtg_engine::queries::pending_description(&asked).is_some());
    let s2 = resolve_top(&option(&asked, P1, pick));
    assert_eq!(s2.object(cub).unwrap().controller, P0);
    assert_eq!(s2.object(elves).unwrap().controller, P1);

    // The ability: the caster names its own target only.
    let pit = s.find_on_battlefield_named(P0, "Pit").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let asked = activate(
        &s,
        P0,
        pit,
        0,
        vec![Target::Object(bears)],
        Payment::default(),
    )
    .unwrap();
    let Some(Decision::ChooseTargetOfOpponentsChoice { candidates, .. }) = &asked.pending else {
        panic!("{:?}", asked.pending);
    };
    let pick = candidates
        .iter()
        .position(|t| *t == Target::Object(elves))
        .unwrap();
    let s3 = resolve_top(&option(&asked, P1, pick));
    assert!(s3.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert!(s3.object(bears).unwrap().tapped);

    // One legal choice: no decision.
    let one = Scenario::new()
        .card_in_hand(P0, evangel_card())
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let evangel = one.find_in_hand_named(P0, "Evangel").unwrap();
    let cast = cast_from(&one, P0, evangel, vec![], Payment::default()).unwrap();
    assert!(cast.pending.is_none());
    assert_eq!(cast.stack.len(), 1);
}

/// Rule 601.2c: two targets of an opponent's choice among the caster's own
/// (Volcanic Offering's shape) are asked for one after the other, each going
/// to its own place in the spell; the caster names only theirs.
#[test]
fn rule_601_2c_two_targets_of_an_opponents_choice() {
    let creature = || TargetSpec::object(ObjectFilter::creature().opponent_controls());
    let artifact = || {
        TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .opponent_controls(),
        )
    };
    let rift = CardDefinition::instant(OracleId::new("test-rift"), "Rift", "{0}").spell(
        vec![
            artifact(),
            artifact().of_an_opponents_choice().separate_word(),
            creature().separate_word(),
            creature().of_an_opponents_choice().separate_word(),
        ],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::Destroy(Objects::Target(1)),
            Effect::Tap(Objects::Target(2)),
            Effect::Destroy(Objects::Target(3)),
        ]),
    );
    let relic = |n: &str| CardDefinition::artifact(OracleId::new(n), n, "{0}");
    let s = Scenario::new()
        .card_in_hand(P0, rift)
        .permanent(P1, relic("One"))
        .permanent(P1, relic("Two"))
        .battlefield(P1, &[LLANOWAR_ELVES, BEAR_CUB])
        .build();
    let rift = s.find_in_hand_named(P0, "Rift").unwrap();
    let here = |name: &str| s.find_on_battlefield_named(P1, name).unwrap();
    let (one, two) = (here("One"), here("Two"));
    let (elves, cub) = (here("Llanowar Elves"), here("Bear Cub"));
    let cast = |targets: &[ObjectId]| {
        let targets = targets.iter().map(|t| Target::Object(*t)).collect();
        cast_from(&s, P0, rift, targets, Payment::default())
    };
    assert!(cast(&[one, two, elves]).is_err(), "an opponent's to choose");
    assert!(cast(&[one]).is_err(), "the caster's second target");
    let asked = cast(&[one, elves]).unwrap();
    let asked = opponent_targets(&asked, P1, two);
    let Some(Decision::ChooseTargetOfOpponentsChoice {
        index, candidates, ..
    }) = &asked.pending
    else {
        panic!("{:?}", asked.pending);
    };
    assert_eq!((*index, candidates.len()), (3, 2));
    let s = resolve_top(&opponent_targets(&asked, P1, cub));
    assert!(s.object(one).unwrap().tapped && s.object(elves).unwrap().tapped);
    assert!(s.find_on_battlefield_named(P1, "Two").is_none());
    assert!(s.find_on_battlefield_named(P1, "Bear Cub").is_none());
}

/// Rules 601.2d / 115.6 / 107.1c: "X damage divided as you choose among
/// any number of targets" may take no targets whatever X is (any number
/// includes zero; Fireball's ruling: "You may cast Fireball with zero
/// targets, regardless of the value chosen for X"; Magmatic Core's: "You
/// can choose zero targets"); with targets chosen, every unit is divided
/// among them, each getting at least one.
#[test]
fn rule_601_2d_any_number_of_divided_targets_may_be_none() {
    let jaws = || {
        CardDefinition::instant(OracleId::new("test-jaws"), "Test Jaws", "{0}").spell(
            vec![TargetSpec::any_target().divided_amount(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent().subtype("Mountain").you_control(),
                ),
                what: Aggregate::Count,
            })],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
    };
    let s = Scenario::new().card_in_hand(P0, jaws()).build();
    let card = s.find_in_hand_named(P0, "Test Jaws").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1, "it resolved");
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .card_in_hand(P0, jaws())
        .build();
    let card = s.find_in_hand_named(P0, "Test Jaws").unwrap();
    let none = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(none.player(P1).life, 20, "no targets, nothing dealt");
    assert_eq!(none.player(P0).graveyard.len(), 1, "it resolved");
    assert!(
        cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).is_err(),
        "one target listed once leaves a unit undivided"
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Player(P1), Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
}

/// Rules 601.2c / 205.3m: "two target creatures that share no creature
/// types" (Rivals' Duel): an object that is every creature type shares one
/// with any creature that has one. Rule 608.2b: the requirement is checked
/// again as the spell resolves; once the two share a type, neither is a
/// legal target (Rivals' Duel's ruling: it doesn't resolve).
#[test]
fn targets_that_share_no_creature_type() {
    let duel = || {
        CardDefinition::sorcery(OracleId::new("test-duel"), "Duel", "{0}").spell(
            vec![
                TargetSpec::creature().together(Together::ShareNo(SharedQuality::CreatureType)),
                TargetSpec::creature(),
            ],
            Effect::Tap(Objects::EachTarget),
        )
    };
    let board = || {
        Scenario::new()
            .permanent(P0, test_creature("elf-a", &["Elf", "Warrior"], 1))
            .permanent(P1, test_creature("elf-b", &["Elf", "Druid"], 1))
            .permanent(P1, test_creature("goblin", &["Goblin"], 1))
            .permanent(
                P1,
                test_creature("shifter", &["Shapeshifter"], 1)
                    .with_keywords(&[Keyword::Changeling]),
            )
    };
    let pick = |a: &'static str, b: &'static str| {
        move |s: &GameState| {
            let find = |n: &str| {
                s.find_on_battlefield_named(P0, n)
                    .or_else(|| s.find_on_battlefield_named(P1, n))
                    .unwrap()
            };
            vec![Target::Object(find(a)), Target::Object(find(b))]
        }
    };
    let s = resolve_top(&cast_inline(board(), duel(), pick("elf-a", "goblin")).unwrap());
    let goblin = s.find_on_battlefield_named(P1, "goblin").unwrap();
    assert!(s.object(goblin).unwrap().tapped);
    for (a, b) in [("elf-a", "elf-b"), ("goblin", "shifter")] {
        assert!(
            matches!(
                cast_inline(board(), duel(), pick(a, b)),
                Err(InvalidAction::InvalidChoice { .. })
            ),
            "{a} and {b} share a type"
        );
    }
    // The Goblin becomes every creature type in response.
    let mask = CardDefinition::instant(OracleId::new("test-mask"), "Mask", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                all_creature_types: true,
                ..Default::default()
            }),
        ),
    );
    let s = cast_inline(
        board().card_in_hand(P0, mask),
        duel(),
        pick("elf-a", "goblin"),
    )
    .unwrap();
    let goblin = s.find_on_battlefield_named(P1, "goblin").unwrap();
    let mask = s.find_in_hand_named(P0, "Mask").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            mask,
            vec![Target::Object(goblin)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    let elf = s.find_on_battlefield_named(P0, "elf-a").unwrap();
    assert!(!s.object(elf).unwrap().tapped, "neither target was legal");
    assert!(!s.object(goblin).unwrap().tapped);
}

/// Rule 608.2b: "with total power N or less" and "with total mana value N
/// or less" are checked again as the spell resolves, among the targets still
/// legal: once they're past it together, none of them is a legal target.
#[test]
fn targets_with_a_total_limit_are_checked_again_as_the_spell_resolves() {
    let with_cost = |name: &'static str, cost: &str, power: i32| {
        CardDefinition::creature(OracleId::new(name), name, cost, &["Elf"], power, 3)
    };
    let respond = |limit: Together, effect: Effect| {
        let tapper = CardDefinition::sorcery(OracleId::new("test-tapper"), "Tapper", "{0}").spell(
            vec![TargetSpec::creature().any_number().together(limit)],
            Effect::Tap(Objects::EachTarget),
        );
        let answer = CardDefinition::instant(OracleId::new("test-answer"), "Answer", "{0}")
            .spell(vec![TargetSpec::creature()], effect);
        let board = Scenario::new()
            .permanent(P0, with_cost("a", "{2}", 2))
            .permanent(P0, with_cost("b", "{2}", 2))
            .permanent(P0, with_cost("big", "{5}", 2))
            .card_in_hand(P0, answer);
        let find = |s: &GameState, n: &str| s.find_on_battlefield_named(P0, n);
        let both = |s: &GameState| ["a", "b"].map(|n| Target::Object(find(s, n).unwrap()));
        let s = cast_inline(board, tapper, |s| both(s).to_vec()).unwrap();
        let (a, b) = (find(&s, "a").unwrap(), find(&s, "b").unwrap());
        let answer = s.find_in_hand_named(P0, "Answer").unwrap();
        let s = cast_from(&s, P0, answer, vec![Target::Object(a)], Payment::default()).unwrap();
        let s = resolve_top(&resolve_top(&s));
        assert!(s.stack.is_empty());
        [a, b].map(|id| s.object(id).is_some_and(|o| o.tapped))
    };
    let power = || Together::TotalPowerAtMost(Amount::Fixed(4));
    let mana_value = || Together::TotalManaValueAtMost(Amount::Fixed(4));
    let copy_the_big_one = || Effect::BecomeCopy {
        what: Objects::Target(0),
        of: Objects::Matching(ObjectFilter::creature().named("big")),
        except: CopyExceptions::default(),
        keep_this_ability: false,
        until_end_of_turn: false,
    };
    // Past the total, neither is tapped; still within it, both are.
    let bigger = || Effect::pump(Objects::Target(0), 1, 0);
    assert_eq!(respond(power(), bigger()), [false, false]);
    assert_eq!(respond(mana_value(), bigger()), [true, true]);
    assert_eq!(respond(mana_value(), copy_the_big_one()), [false, false]);
    assert_eq!(respond(power(), copy_the_big_one()), [true, true]);
    // One that's gone leaves the other.
    let gone = || Effect::Destroy(Objects::Target(0));
    assert_eq!(respond(power(), gone()), [false, true]);
}

/// "When this creature enters, return target creature card of an
/// opponent's choice from your graveyard to your hand" (Mausoleum Turnkey).
fn test_turnkey() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-turnkey"),
        "Test Turnkey",
        "{0}",
        &["Ogre"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .targets_chosen_by(PlayerRef::EachOpponent),
    )
}

/// Rules 603.3d / 601.2c / 115.1 / 608.2b: when an opponent chooses a
/// triggered ability's target, "you" in the target's requirements still
/// means the ability's controller: the opponent picks among the
/// controller's graveyard (not their own), the client is offered those,
/// and the target is still legal as the ability resolves.
#[test]
fn rule_603_3d_an_opponents_choice_of_target_from_your_graveyard() {
    let s = Scenario::new()
        .card_in_hand(P0, test_turnkey())
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let turnkey = s.find_in_hand_named(P0, "Test Turnkey").unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, turnkey)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { player: P1, .. })),
        "{:?}",
        s.pending
    );
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let options = queries::target_options(&s, P1, &queries::TargetQuery::pending()).unwrap();
    let mut legal = options[0].legal.clone();
    legal.sort_by_key(|t| format!("{t:?}"));
    let mut want = vec![Target::Object(bears), Target::Object(angel)];
    want.sort_by_key(|t| format!("{t:?}"));
    assert_eq!(legal, want, "creature cards in P0's graveyard");
    let bad = apply(
        &s,
        GameAction::ChooseTargets {
            player: P1,
            targets: vec![Target::Object(cub)],
        },
        &ApplyFlags::NONE,
    );
    assert!(bad.is_err(), "not a card in the controller's graveyard");
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Rule 603.3d: with no creature card in the controller's graveyard, the
/// ability is removed from the stack, whatever the opponent's graveyard
/// holds.
#[test]
fn rule_603_3d_an_opponents_choice_with_nothing_in_your_graveyard() {
    let s = Scenario::new()
        .card_in_hand(P0, test_turnkey())
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let turnkey = s.find_in_hand_named(P0, "Test Turnkey").unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, turnkey)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(s.pending.is_none() || !matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(s.stack.is_empty());
}

/// "Whenever a player chooses one or more targets, you gain 1 life" and,
/// `changing`, "you may change the target or targets" made by its
/// controller's opponent.
fn watcher(changing: bool) -> CardDefinition {
    let filter = EventFilter::new(EventKind::TargetsChosen);
    let effect = if changing {
        Effect::seq(vec![
            Effect::gain_life(1),
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChangeAnyTargetsOfTarget {
                    target: Objects::Triggering,
                }),
            },
        ])
    } else {
        Effect::gain_life(1)
    };
    CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::On(filter.with(EventPredicate::Not(Box::new(
                EventPredicate::TargetsChangedBy(
                    ObjectFilter::in_zone(FilterZone::Any).named("Test Watcher"),
                ),
            )))),
            vec![],
            effect,
        ),
    )
}

/// "{0}: This deals 1 damage to any target."
fn pinger() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-pinger"), "Test Pinger", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        ),
    )
}

fn pinger_on(s: &GameState) -> ObjectId {
    s.permanents()
        .find(|o| o.card.name == "Test Pinger")
        .unwrap()
        .id
}

/// Rules 115.1 / 601.2c / 602.2b / 603.3d: choosing targets for a spell, an
/// activated ability or a triggered ability is one event each; a spell
/// without targets is none.
#[test]
fn a_player_chooses_targets_once_for_each_spell_or_ability() {
    let s = Scenario::new()
        .permanent(P0, watcher(false))
        .permanent(P1, pinger())
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT, ORNITHOPTER])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let none = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    assert_eq!(none.stack.len(), 1);
    let bolt = vec![Target::Player(P1)];
    let s = cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::tap(&[mountain]));
    assert_eq!(s.stack.len(), 2, "the bolt and the trigger");
    let s = act(&s, GameAction::pass(P0));
    let ping = pinger_on(&s);
    let s = activate(
        &s,
        P1,
        ping,
        0,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 4, "an opponent's ability, too");
}

/// Rules 115.7c / 608.2d: the player the effect names changes the targets,
/// of an ability as of a spell; changing them is choosing targets, except
/// by what the trigger leaves out.
#[test]
fn another_player_changes_the_targets_of_an_ability() {
    let s = Scenario::new()
        .permanent(P0, watcher(true))
        .permanent(P0, pinger())
        .build();
    let ping = pinger_on(&s);
    let s = activate(
        &s,
        P0,
        ping,
        0,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(
        matches!(
            &s.pending,
            Some(Decision::EffectChoice {
                player: P1,
                choice: EffectChoice::NewTargets { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    assert_eq!(s.stack.len(), 1, "its own change doesn't trigger it");
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

/// Rules 601.2c / 608.2b: "two target creatures controlled by the same
/// player" (Incriminate) describes both: once one of them has changed
/// controller neither is a legal target, and the spell doesn't resolve.
/// Likewise "controlled by different players" (Run Away Together's ruling)
/// once one player controls both.
#[test]
fn targets_described_by_their_controllers_are_checked_again() {
    let take = |what: &str| {
        CardDefinition::instant(OracleId::new(what), what, "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
    };
    let after = |spell: &OracleId, others: (PlayerId, PlayerId), taken: &OracleId| {
        let s = Scenario::new()
            .battlefield(others.0, &[BEAR_CUB])
            .battlefield(others.1, &[GRIZZLY_BEARS])
            .hand(P0, std::slice::from_ref(spell))
            .card_in_hand(P0, take("Test Take"))
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let cub = s.find_on_battlefield(others.0, &BEAR_CUB).unwrap();
        let grizzly = s.find_on_battlefield(others.1, &GRIZZLY_BEARS).unwrap();
        let taken = if *taken == BEAR_CUB { cub } else { grizzly };
        let s = cast(
            &s,
            P0,
            spell,
            vec![Target::Object(cub), Target::Object(grizzly)],
            Payment::from_pool(),
        );
        let take = s.find_in_hand_named(P0, "Test Take").unwrap();
        let s = resolve_top(
            &cast_from(
                &s,
                P0,
                take,
                vec![Target::Object(taken)],
                Payment::default(),
            )
            .unwrap(),
        );
        assert_eq!(s.object(taken).unwrap().controller, P0);
        resolve_top(&s)
    };
    for taken in [BEAR_CUB, GRIZZLY_BEARS] {
        let s = after(&INCRIMINATE, (P1, P1), &taken);
        assert!(s.pending.is_none());
        assert_eq!(s.permanents().count(), 2, "nothing is sacrificed");
    }
    let s = after(&RUN_AWAY_TOGETHER, (P0, P1), &GRIZZLY_BEARS);
    assert_eq!(s.permanents().count(), 2, "nothing returns to a hand");
}

/// Rules 602.2b / 608.2b: "choose target opponent who has more life than
/// you do as you activate this ability" is asked only then (Keeper of the
/// Flame's ruling); "target player who ..." is asked again.
#[test]
fn a_target_condition_about_the_activation_is_not_checked_again() {
    let more_life = || Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
            Box::new(Amount::LifeOf(PlayerRef::Controller)),
        ),
        n: 1,
    };
    for (spec, hit) in [
        (TargetSpec::opponent_who_as_chosen(more_life()), true),
        (TargetSpec::player_who(more_life()), false),
    ] {
        let keeper = CardDefinition::creature(OracleId::new("t"), "Test Keeper", "{1}", &[], 1, 2)
            .with_ability(Ability::activated(
                vec![Cost::Tap],
                vec![spec],
                Effect::damage(2, 0),
            ));
        let s = Scenario::new()
            .permanent(P0, keeper)
            .card_in_hand(
                P0,
                CardDefinition::instant(OracleId::new("test-gain"), "Test Gain", "{0}")
                    .spell(vec![], Effect::gain_life(5)),
            )
            .life(P1, 21)
            .build();
        let keeper = s.find_on_battlefield_named(P0, "Test Keeper").unwrap();
        let go = |t| {
            activate(
                &s,
                P0,
                keeper,
                0,
                vec![Target::Player(t)],
                Payment::default(),
            )
        };
        assert!(go(P0).is_err());
        let s = go(P1).unwrap();
        let gain = s.find_in_hand_named(P0, "Test Gain").unwrap();
        let s = resolve_top(&cast_from(&s, P0, gain, vec![], Payment::default()).unwrap());
        let s = resolve_top(&s);
        assert_eq!(s.player(P1).life, if hit { 19 } else { 21 });
    }
}

/// Rules 115.7a / 115.9c: "change the target of target spell or ability that
/// targets only this creature. The new target must be a creature": a player
/// can't be chosen though the spell could target one, and with no other
/// creature nothing changes. A spell that targets it twice changes both.
#[test]
fn a_new_target_must_be_what_the_effect_says() {
    let wyvern = || {
        CardDefinition::creature(
            OracleId::new("test-wyvern"),
            "Test Wyvern",
            "{1}",
            &[],
            4,
            3,
        )
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::spell_or_ability_that_targets_only(
                ObjectFilter::attached_self(),
            )],
            Effect::change_target_to(0, TargetFilter::Object(ObjectFilter::creature())),
        ))
    };
    let twice = CardDefinition::instant(OracleId::new("test-twice"), "Test Twice", "{0}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::any_target().separate_word(),
        ],
        Effect::seq(vec![Effect::damage(1, 0), Effect::damage(1, 1)]),
    );
    let start = |others: &[OracleId]| {
        Scenario::new()
            .active_player(P1)
            .hand(P1, &[LIGHTNING_BOLT])
            .card_in_hand(P1, twice.clone())
            .mana(P1, ManaType::Red, 1)
            .permanent(P0, wyvern())
            .battlefield(P1, others)
            .build()
    };
    let bolt = |s: &GameState, t: Target| {
        let s = cast(s, P1, &LIGHTNING_BOLT, vec![t], Payment::from_pool());
        act(&s, GameAction::pass(P1))
    };
    let use_it = |s: &GameState| {
        let me = s.find_on_battlefield_named(P0, "Test Wyvern").unwrap();
        let spell = s.stack[0].source_object();
        activate(
            s,
            P0,
            me,
            0,
            vec![Target::Object(spell)],
            Payment::default(),
        )
    };
    let s = start(&[HILL_GIANT]);
    let me = s.find_on_battlefield_named(P0, "Test Wyvern").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(use_it(&bolt(&s, Target::Player(P0))).is_err());
    assert!(use_it(&bolt(&s, Target::Object(giant))).is_err());
    let asked = resolve_top(&use_it(&bolt(&s, Target::Object(me))).unwrap());
    let options = queries::target_options(&asked, P0, &Default::default()).unwrap();
    assert_eq!(options[0].legal, vec![Target::Object(giant)]);
    for bad in [Target::Player(P1), Target::Object(me)] {
        assert!(
            apply(
                &asked,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![bad]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s2 = resolve_top(&choose_targets(&asked, P0, vec![Target::Object(giant)]));
    assert!(s2.object(giant).is_none());
    // No other creature: the target is unchanged.
    let alone = start(&[]);
    let me2 = alone.find_on_battlefield_named(P0, "Test Wyvern").unwrap();
    let s3 = resolve_top(&use_it(&bolt(&alone, Target::Object(me2))).unwrap());
    assert!(s3.pending.is_none());
    assert_eq!(s3.stack[0].targets, vec![Target::Object(me2)]);
    // Targeting it twice.
    let spell = s.find_in_hand_named(P1, "Test Twice").unwrap();
    let both = vec![Target::Object(me), Target::Object(me)];
    let s = act(
        &cast_from(&s, P1, spell, both, Payment::default()).unwrap(),
        GameAction::pass(P1),
    );
    let asked = resolve_top(&use_it(&s).unwrap());
    let s = choose_targets(
        &asked,
        P0,
        vec![Target::Object(giant), Target::Object(giant)],
    );
    assert_eq!(resolve_top(&s).object(giant).unwrap().damage, 2);
}

/// A {0} instant with this text.
fn zero(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, "{0}").spell(targets, effect)
}

/// P1's `spell` with `targets` on the stack, and P0's `answer` to it
/// resolving.
fn answered(s: &GameState, spell: &str, targets: Vec<Target>, answer: &str) -> GameState {
    let cast = |s: &GameState, p, name: &str, targets| {
        let card = s.find_in_hand_named(p, name).unwrap();
        cast_from(s, p, card, targets, Payment::default()).unwrap()
    };
    let s = act(&cast(s, P1, spell, targets), GameAction::pass(P1));
    let on = vec![Target::Object(s.stack[0].source_object())];
    resolve_top(&cast(&s, P0, answer, on))
}

/// Rules 115.9a / 115.7a / 115.7f: a spell dividing its effect among
/// targets, with everything on one, has a single target; changed, all of it
/// goes to one new target.
#[test]
fn a_divided_effect_on_one_target_has_a_single_target() {
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(
            P1,
            zero(
                "Test Arc",
                vec![TargetSpec::any_target().divided(3)],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
            ),
        )
        .card_in_hand(
            P0,
            zero(
                "Test Shunt",
                vec![TargetSpec::object(
                    ObjectFilter::spell().with_single_target(),
                )],
                Effect::change_target(0),
            ),
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = Target::Object(s.find_on_battlefield(P1, &HILL_GIANT).unwrap());
    let me = Target::Player(P0);
    let asked = answered(&s, "Test Arc", vec![me; 3], "Test Shunt");
    let split = GameAction::ChooseTargets {
        player: P0,
        targets: vec![giant, giant, Target::Player(P1)],
    };
    assert!(apply(&asked, split, &ApplyFlags::NONE).is_err());
    let s2 = resolve_top(&choose_targets(&asked, P0, vec![giant; 3]));
    assert!(s2.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // Among two targets, it doesn't have a single one.
    let arc = s.find_in_hand_named(P1, "Test Arc").unwrap();
    let s = cast_from(&s, P1, arc, vec![me, me, giant], Payment::default()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let shunt = s.find_in_hand_named(P0, "Test Shunt").unwrap();
    let on = vec![Target::Object(s.stack[0].source_object())];
    assert!(cast_from(&s, P0, shunt, on, Payment::default()).is_err());
}

/// Rules 115.7b / 115.7f / 115.1: "change a target of target spell to this
/// creature": all the damage a divided effect had for that target goes to
/// the creature, which becomes the target of the spell; a target that would
/// be there twice can't be made one.
#[test]
fn a_changed_target_takes_its_whole_share_and_becomes_the_target() {
    let skite = CardDefinition::creature(OracleId::new("t-skite"), "Test Skite", "{1}", &[], 0, 4)
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::object(ObjectFilter::spell())],
            Effect::ChangeATargetTo {
                target: Objects::Target(0),
                to: Objects::This,
            },
        ))
        .with_ability(Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(
            P1,
            zero(
                "Test Arc",
                vec![TargetSpec::any_target().divided(3)],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
            ),
        )
        .permanent(P0, skite)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Skite").unwrap();
    let giant = Target::Object(s.find_on_battlefield(P1, &HILL_GIANT).unwrap());
    let used = |targets: Vec<Target>| {
        let arc = s.find_in_hand_named(P1, "Test Arc").unwrap();
        let s = cast_from(&s, P1, arc, targets, Payment::default()).unwrap();
        let s = act(&s, GameAction::pass(P1));
        let on = vec![Target::Object(s.stack[0].source_object())];
        // Resolve the ability alone, whatever triggered above it.
        let mut s = activate(&s, P0, me, 0, on, Payment::default()).unwrap();
        while s.stack.last().is_some_and(|e| e.triggered) {
            s = resolve_top(&s);
        }
        resolve_top(&s)
    };
    let s1 = used(vec![Target::Player(P0); 3]);
    assert!(s1.pending.is_none());
    assert_eq!(s1.stack[0].targets, vec![Target::Object(me); 3]);
    assert_eq!(s1.stack.len(), 2, "it became the target");
    assert_eq!(resolve_stack(&s1).player(P0).life, 21);
    // Among two targets, the ability's controller chooses which one moves.
    let s2 = option(
        &used(vec![Target::Player(P0), Target::Player(P0), giant]),
        P0,
        0,
    );
    let me = Target::Object(me);
    assert_eq!(s2.stack[0].targets, vec![me, me, giant]);
    let s3 = used(vec![me, giant, giant]);
    assert!(s3.pending.is_none());
    assert_eq!(s3.stack[0].targets, vec![me, giant, giant]);
}

/// Rule 115.7e: only the final set of targets counts: two targets
/// controlled by the same player may both go to the other player's
/// creatures, or change places.
#[test]
fn all_the_targets_change_together() {
    let pair = zero(
        "Test Pair",
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().same_controller_as(0),
        ],
        Effect::Tap(Objects::Target(0)),
    );
    let all = zero(
        "Test All",
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::ChangeTheTargetsOfTarget { target: 0 },
    );
    let start = |mine: &[OracleId]| {
        Scenario::new()
            .active_player(P1)
            .card_in_hand(P1, pair.clone())
            .card_in_hand(P0, all.clone())
            .battlefield(P0, mine)
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
            .build()
    };
    let ids = |s: &GameState, p| -> Vec<Target> {
        let of = |o: &&mtg_engine::object::GameObject| o.controller == p;
        s.permanents()
            .filter(of)
            .map(|o| Target::Object(o.id))
            .collect()
    };
    let s = start(&[BEAR_CUB, SAVANNAH_LIONS]);
    let (mine, theirs) = (ids(&s, P0), ids(&s, P1));
    let asked = answered(&s, "Test Pair", theirs.clone(), "Test All");
    let one_each = GameAction::ChooseTargets {
        player: P0,
        targets: vec![mine[0], theirs[0]],
    };
    assert!(apply(&asked, one_each, &ApplyFlags::NONE).is_err());
    assert_eq!(
        choose_targets(&asked, P0, mine.clone()).stack[0].targets,
        mine
    );
    let alone = start(&[]);
    let theirs = ids(&alone, P1);
    let asked = answered(&alone, "Test Pair", theirs.clone(), "Test All");
    let swapped = vec![theirs[1], theirs[0]];
    let s = choose_targets(&asked, P0, swapped.clone());
    assert_eq!(s.stack[0].targets, swapped);
}

/// Rule 115.9c: "a spell that targets only a single permanent or player"
/// counts the different ones, however many times each was chosen.
#[test]
fn a_spell_targeting_one_creature_twice_targets_only_it() {
    let twice = zero(
        "Test Twice",
        vec![
            TargetSpec::creature(),
            TargetSpec::any_target().separate_word(),
        ],
        Effect::seq(vec![Effect::damage(1, 0), Effect::damage(1, 1)]),
    );
    let stop = zero(
        "Test Stop",
        vec![TargetSpec::object(ObjectFilter::spell().single_target())],
        Effect::counter(0),
    );
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P1, twice)
        .card_in_hand(P0, stop)
        .battlefield(P0, &[HILL_GIANT])
        .build();
    let giant = Target::Object(s.find_on_battlefield(P0, &HILL_GIANT).unwrap());
    let s = answered(&s, "Test Twice", vec![giant; 2], "Test Stop");
    assert!(s.stack.is_empty());
}

/// Rules 115.7 / 601.2a: "whenever a spell or ability is put onto the
/// stack, if it has a single target, reselect its target at random": for a
/// spell, an activated ability, and a copy; not for one with no target or
/// two. Any legal target may come up, and nothing else.
#[test]
fn a_single_target_reselected_at_random() {
    let grip = CardDefinition::enchantment(OracleId::new("test-grip"), "Test Grip", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::PutOnStackWithOneTarget)),
            vec![],
            Effect::reselect_target_at_random(Objects::Triggering),
        ));
    let smite = CardDefinition::instant(OracleId::new("test-smite"), "Smite", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let twin = CardDefinition::instant(OracleId::new("test-twin"), "Twin", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::Destroy(Objects::Target(1)),
        ]),
    );
    let base = Scenario::new()
        .permanent(P1, grip)
        .permanent(P0, pinger())
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, ORNITHOPTER])
        .card_in_hand(P0, smite)
        .card_in_hand(P0, twin)
        .build();
    let cub = base.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = base.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let thopter = base.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let mut seen = vec![];
    for seed in 0..40 {
        let mut s = base.clone();
        s.rng = mtg_engine::rng::Rng::new(seed);
        let s = cast(
            &s,
            P0,
            &OracleId::new("test-smite"),
            vec![Target::Object(bears)],
            Payment::default(),
        );
        assert_eq!(s.stack.len(), 2, "the grip triggered");
        assert_eq!(s.stack[0].targets, vec![Target::Object(bears)]);
        let s = resolve_top(&s);
        assert_eq!(s.stack.len(), 1, "it doesn't trigger again");
        let to = s.stack[0].targets.clone();
        if !seen.contains(&to) {
            seen.push(to);
        }
    }
    seen.sort_by_key(|t| format!("{t:?}"));
    let mut all: Vec<Vec<Target>> = [cub, bears, thopter]
        .iter()
        .map(|c| vec![Target::Object(*c)])
        .collect();
    all.sort_by_key(|t| format!("{t:?}"));
    assert_eq!(seen, all);

    let two = vec![Target::Object(cub), Target::Object(bears)];
    let s = cast(
        &base,
        P0,
        &OracleId::new("test-twin"),
        two,
        Payment::default(),
    );
    assert_eq!(s.stack.len(), 1, "two targets");
    let ping = pinger_on(&base);
    let s = activate(
        &base,
        P0,
        ping,
        0,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "an activated ability");
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
}

/// Rules 601.2c / 608.2b: "any number of target creatures with equal
/// toughness": all the same as they're chosen, and again among those still
/// legal as it resolves, or none is legal; a lone target needs nothing.
#[test]
fn targets_with_equal_toughness() {
    let vats = CardDefinition::instant(OracleId::new("test-vats"), "Vats", "{0}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature())
                .any_number()
                .together(Together::EqualToughness),
        ],
        Effect::Destroy(Objects::EachTarget),
    );
    let grow = |name: &str, filter: ObjectFilter| {
        CardDefinition::instant(OracleId::new(name), name, "{0}")
            .spell(vec![], Effect::pump(Objects::Matching(filter), 0, 1))
    };
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .card_in_hand(P0, vats)
        .card_in_hand(P0, grow("Bears", ObjectFilter::creature().subtype("Bear")))
        .card_in_hand(P0, grow("All", ObjectFilter::creature()))
        .build();
    let on = |card| Target::Object(bf(&s, P1, card));
    let (giant, bears, angel) = (on(&HILL_GIANT), on(&GRIZZLY_BEARS), on(&SERRA_ANGEL));
    let play = |s: &GameState, name: &str, targets| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, card, targets, Payment::default())
    };
    let creatures = |s: &GameState| s.creatures_controlled_by(P1).len();
    assert!(play(&s, "Vats", vec![giant, bears]).is_err(), "3 and 2");
    assert!(play(&s, "Vats", vec![]).is_ok());
    // The Bears' toughness is 3 now, as the Giant's.
    let bigger = resolve_top(&play(&s, "Bears", vec![]).unwrap());
    assert!(play(&bigger, "Vats", vec![giant, bears, angel]).is_err());
    let cast = play(&bigger, "Vats", vec![giant, bears]).unwrap();
    assert_eq!(creatures(&resolve_top(&cast)), 1);
    let still = resolve_top(&play(&cast, "All", vec![]).unwrap());
    assert_eq!(creatures(&resolve_top(&still)), 1, "4 each");
    // Unequal, neither is legal: nothing happens.
    let bears_only = play(&s, "Vats", vec![bears]).unwrap();
    let lone = resolve_top(&play(&bears_only, "Bears", vec![]).unwrap());
    assert_eq!(creatures(&resolve_top(&lone)), 2);
    let shrink = CardDefinition::instant(OracleId::new("test-shrink"), "Shrink", "{0}").spell(
        vec![],
        Effect::pump(
            Objects::Matching(ObjectFilter::creature().subtype("Bear")),
            0,
            -1,
        ),
    );
    let s = Scenario::new().card_in_hand(P0, shrink).add_to(&cast);
    let unequal = resolve_top(&play(&s, "Shrink", vec![]).unwrap());
    assert_eq!(creatures(&resolve_top(&unequal)), 3);
}

/// Rules 603.3d / 601.2c / 115.3 (Sea Drake's ruling): a triggered ability
/// that needs two different targets is removed from the stack when there's
/// one, whether it says "two target lands" or "target land ... another
/// target land"; "target land ... target land" is happy with one.
#[test]
fn rule_603_3d_a_trigger_needs_as_many_targets_as_it_says() {
    let land = || TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land));
    let enters = |specs: Vec<TargetSpec>, lands: usize| {
        let id = OracleId::new("test-land-returner");
        let card = CardDefinition::creature(id.clone(), "Returner", "{0}", &[], 1, 1).with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                specs,
                Effect::ReturnToHand(Objects::EachTarget),
            )
            .with_text("When this creature enters, return lands to their owners' hands."),
        );
        let s = Scenario::new()
            .battlefield(P0, &vec![FOREST; lands])
            .card_in_hand(P0, card)
            .build();
        resolve_top(&cast(&s, P0, &id, vec![], Payment::default()))
    };
    let removed = |s: &GameState| s.pending.is_none() && s.stack.is_empty();
    let two = || vec![land().exactly(Amount::Fixed(2))];
    let another = || vec![land(), land()];
    let again = || vec![land(), land().separate_word()];
    assert!(removed(&enters(two(), 0)));
    assert!(removed(&enters(two(), 1)));
    assert!(removed(&enters(another(), 1)));
    assert!(matches!(
        enters(again(), 1).pending,
        Some(Decision::TriggerTargets { .. })
    ));
    for specs in [two(), another(), again()] {
        let s = enters(specs, 2);
        let lands = s.find_all_on_battlefield(P0, &FOREST);
        let targets = lands.into_iter().map(Target::Object).collect();
        let s = resolve_top(&choose_targets(&s, P0, targets));
        assert_eq!(s.player(P0).hand.len(), 2);
    }
}

/// "Counter target loyalty ability of a planeswalker" (rule 606.1: an
/// ability with a loyalty symbol in its cost, "[−X]" too): neither another
/// activated ability of a planeswalker nor a triggered one is a legal
/// target.
#[test]
fn rule_606_1_targeting_a_loyalty_ability() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{0}",
        "Test",
        3,
    )
    .with_ability(Ability::loyalty(1, vec![], Effect::gain_life(1)))
    .with_ability(Ability::activated(
        vec![Cost::LoyaltyMinusX],
        vec![],
        Effect::gain_life(5),
    ))
    .with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![],
        Effect::gain_life(10),
    ));
    let spec = TargetSpec::with_filter(
        TargetFilter::stack_ability(ControllerFilter::Any)
            .loyalty_only()
            .from_source(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
    );
    assert_eq!(
        mtg_engine::queries::describe::describe_target_filter(&spec.filter),
        "loyalty ability of a planeswalker"
    );
    let silence = CardDefinition::instant(OracleId::new("test-hush"), "Test Hush", "{0}")
        .spell(vec![spec], Effect::counter(0));
    let s = Scenario::new()
        .permanent(P0, walker)
        .card_in_hand(P1, silence)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Walker").unwrap();
    let hush = OracleId::new("test-hush");
    let answer = |index: usize, x: Option<u32>| {
        let mut action = GameAction::activate(P0, id, index);
        if let Some(x) = x {
            action = action.x(x);
        }
        let s = apply(&s, action.build(), &ApplyFlags::NONE).unwrap();
        let ability = s.stack[0].ability_id.unwrap();
        let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
        try_cast(
            &s,
            P1,
            &hush,
            vec![Target::Object(ability)],
            Payment::default(),
        )
    };
    for (index, x) in [(0, None), (1, Some(2))] {
        let s = resolve_top(&answer(index, x).unwrap());
        assert!(s.stack.is_empty());
        assert_eq!(s.player(P0).life, 20, "countered");
    }
    assert!(answer(2, None).is_err(), "not a loyalty ability");
}

/// Rule 115.7: "gain control of target spell that targets only a single
/// permanent or player. Copy it, then reselect the targets at random for the
/// spell and the copy. The new targets can't be you or a permanent you
/// control": each instance of "target" on its own, for its new controller;
/// one with no such target stays as it was.
#[test]
fn every_target_reselected_at_random_but_some() {
    let kiss = zero(
        "Test Kiss",
        vec![TargetSpec::object(ObjectFilter::spell().single_target())],
        {
            let reselect = |what| {
                Effect::reselect_targets_at_random_but(
                    what,
                    ControllerFilter::You,
                    ObjectFilter::permanent().you_control(),
                )
            };
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
                Effect::copy_spell_same_targets(0).named("copy"),
                reselect(Objects::Target(0)),
                reselect(Objects::named("copy")),
            ])
        },
    );
    let creature_and_any = |yours: bool| {
        let creature = ObjectFilter::creature();
        zero(
            "Test Twice",
            vec![
                TargetSpec::object(match yours {
                    true => creature.you_control(),
                    false => creature,
                }),
                TargetSpec::any_target().separate_word(),
            ],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        )
    };
    let base = |yours| {
        Scenario::new()
            .active_player(P1)
            .card_in_hand(P1, creature_and_any(yours))
            .card_in_hand(P0, kiss.clone())
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS, ORNITHOPTER])
            .build()
    };
    let theirs = |s: &GameState| {
        [&GRIZZLY_BEARS, &ORNITHOPTER]
            .map(|c| Target::Object(s.find_on_battlefield(P1, c).unwrap()))
    };
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..60 {
        let mut s = base(false);
        s.rng = mtg_engine::rng::Rng::new(seed);
        let giant = Target::Object(s.find_on_battlefield(P0, &HILL_GIANT).unwrap());
        let s = answered(&s, "Test Twice", vec![giant; 2], "Test Kiss");
        assert_eq!(s.stack.len(), 2);
        let [bears, thopter] = theirs(&s);
        for e in &s.stack {
            assert_eq!(e.controller, P0);
            assert!([bears, thopter].contains(&e.targets[0]));
            assert!([bears, thopter, Target::Player(P1)].contains(&e.targets[1]));
            seen.insert(format!("{:?}", e.targets));
        }
    }
    assert_eq!(seen.len(), 6, "each target on its own");
    // "Target creature you control": P0 controls the spell now, so nothing
    // it could target is allowed, and that target alone stays.
    let s = base(true);
    let [bears, thopter] = theirs(&s);
    let s = answered(&s, "Test Twice", vec![bears; 2], "Test Kiss");
    for e in &s.stack {
        assert_eq!(e.targets[0], bears);
        assert!([bears, thopter, Target::Player(P1)].contains(&e.targets[1]));
    }
}

/// Rules 601.2c / 603.3d / 115.3: "any number of target creatures and [...]
/// any number of target artifacts": any number for each instance of the word,
/// one object at most once for each, and once for both if it fits both; one
/// illegal as it resolves is left out of its own.
#[test]
fn any_number_of_targets_for_each_of_two_instances() {
    let golem = |id: &str| {
        CardDefinition::artifact(OracleId::new(id), "Golem", "{0}")
            .also_type(CardType::Creature)
            .with_pt(2, 2)
    };
    let twice = CardDefinition::enchantment(OracleId::new("test-twice"), "Twice", "{0}")
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::creature().any_number(),
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .any_number()
                    .separate_word(),
            ],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::TargetsOfInstance(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
                Effect::Tap(Objects::TargetsOfInstance(1)),
            ]),
        ));
    let kill = CardDefinition::instant(OracleId::new("test-kill"), "Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let board = || {
        Scenario::new()
            .card_in_hand(P0, twice.clone())
            .card_in_hand(P0, kill.clone())
    };
    let cast_it = |s: &GameState, name: &str, targets| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, card, targets, Payment::default()).unwrap()
    };
    // Nothing to target: it's put on the stack all the same (115.6).
    let empty = resolve_top(&cast_it(&board().build(), "Twice", vec![]));
    assert_eq!((empty.stack.len(), empty.pending.is_none()), (1, true));

    let s = board()
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT, SOL_RING])
        .permanent(P0, golem("test-golem"))
        .build();
    let s = resolve_top(&cast_it(&s, "Twice", vec![]));
    assert_prompt_from_catalog("two instances of any number of targets", &s);
    let [cub, giant, ring] = [&BEAR_CUB, &HILL_GIANT, &SOL_RING].map(|c| bf(&s, P0, c));
    let golem = s.find_on_battlefield_named(P0, "Golem").unwrap();
    let object = Target::Object;
    // A place for each creature there is, then the artifacts.
    let chosen = |targets: &[Target]| {
        let targets = targets.to_vec();
        let action = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    let none = Target::Unchosen;
    assert!(chosen(&[object(cub), object(cub)]).is_err());
    assert!(chosen(&[object(ring)]).is_err());
    assert!(chosen(&[none, none, none, object(cub)]).is_err());
    assert!(chosen(&[none, none, none, object(ring), object(ring)]).is_err());
    let s = chosen(&[
        object(cub),
        object(golem),
        none,
        object(golem),
        object(ring),
    ])
    .unwrap();
    let state = |s: &GameState, id| {
        let o = s.object(id).unwrap();
        (o.counter(&CounterKind::PlusOnePlusOne), o.tapped)
    };
    let done = resolve_top(&s);
    let states = [cub, giant, golem, ring].map(|id| state(&done, id));
    assert_eq!(states, [(1, false), (0, false), (1, true), (0, true)]);
    let killed = resolve_top(&cast_it(&s, "Kill", vec![object(golem)]));
    let done = resolve_top(&killed);
    assert_eq!(
        [cub, ring].map(|id| state(&done, id)),
        [(1, false), (0, true)]
    );
}

/// Rules 608.2c / 115.9b: "target spell or ability if it's an opponent's and
/// if it targets you or a permanent you control": any spell or ability can
/// be the target, and what it's like is asked as this resolves.
#[test]
fn a_spell_or_ability_judged_as_the_effect_resolves() {
    let theirs_at_yours = TargetFilter::AnyOf(vec![
        TargetFilter::Object(
            ObjectFilter::spell()
                .controlled_by(ControllerFilter::Opponent)
                .any_of(vec![
                    ObjectFilter::spell().targeting_player(ControllerFilter::You),
                    ObjectFilter::spell().targeting(ObjectFilter::permanent().you_control()),
                ]),
        ),
        TargetFilter::stack_ability(ControllerFilter::Opponent).that_targets(
            Some(ObjectFilter::permanent().you_control()),
            Some(ControllerFilter::You),
        ),
    ]);
    let judge = CardDefinition::instant(OracleId::new("test-judge"), "Test Judge", "{0}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell()),
            TargetFilter::stack_ability(ControllerFilter::Any),
        ]))],
        Effect::when(
            Condition::SpellOrAbilityMatches {
                what: Objects::Target(0),
                filter: theirs_at_yours,
            },
            Effect::gain_life(1),
        ),
    );
    // What P0's Test Judge gains when `by` first aims at `at`.
    let gains = |by: PlayerId, ability: bool, at: fn(&GameState) -> Target| {
        let s = Scenario::new()
            .permanent(by, pinger())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(by, &[LIGHTNING_BOLT])
            .mana(by, ManaType::Red, 1)
            .card_in_hand(P0, judge.clone())
            .active_player(by)
            .build();
        let s = if ability {
            activate(&s, by, pinger_on(&s), 0, vec![at(&s)], Payment::default()).unwrap()
        } else {
            cast(&s, by, &LIGHTNING_BOLT, vec![at(&s)], Payment::from_pool())
        };
        let s = if by == P0 {
            s
        } else {
            apply(&s, GameAction::pass(by), &ApplyFlags::NONE).unwrap()
        };
        let aimed = s.stack[0]
            .ability_id
            .unwrap_or_else(|| s.stack[0].source_object());
        let card = s.find_in_hand_named(P0, "Test Judge").unwrap();
        let before = s.player(P0).life;
        let on = vec![Target::Object(aimed)];
        let s = resolve_top(&cast_from(&s, P0, card, on, Payment::default()).unwrap());
        assert_eq!(s.stack.len(), 1);
        s.player(P0).life - before
    };
    let you = |_: &GameState| Target::Player(P0);
    let them = |_: &GameState| Target::Player(P1);
    let bears = |s: &GameState| Target::Object(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    for ability in [false, true] {
        assert_eq!(gains(P1, ability, you), 1, "ability: {ability}");
        assert_eq!(gains(P1, ability, bears), 1, "ability: {ability}");
        assert_eq!(gains(P1, ability, them), 0, "ability: {ability}");
        assert_eq!(gains(P0, ability, you), 0, "ability: {ability}");
    }
}
