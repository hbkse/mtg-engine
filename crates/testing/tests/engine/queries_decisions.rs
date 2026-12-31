//! The pending decision in words (`queries::pending_description`) and the
//! labels of its options
//! (`queries::choice_labels`).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::queries;
use mtg_engine::*;

fn described(s: &GameState) -> DecisionDescription {
    queries::pending_description(s).expect("a pending decision has a description")
}

fn labels(s: &GameState) -> Vec<String> {
    queries::choice_labels(s)
}

/// Spinerock Tyrant copies Tweeze, cast at P1: the "you may choose new
/// targets for the copy" decision is pending (rule 707.10c).
fn tweeze_copied() -> GameState {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[SPINEROCK_TYRANT])
        .hand(P0, &[TWEEZE, ISLAND])
        .build();
    let s = cast(
        &s,
        P0,
        &TWEEZE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // The Tyrant's trigger resolves: "you may copy it".
    let s = resolve_top(&s);
    act(
        &s,
        GameAction::ChooseOption {
            player: P0,
            option: 1,
        },
    )
}

/// Rules 707.10c / 115.7d: the copy's decision says what it is and what it
/// targets now, and carries those targets; answering with them keeps them.
#[test]
fn copy_new_targets_carries_its_words_and_current_targets() {
    let s = tweeze_copied();
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::NewTargets {
                copy: true,
                must_change: false,
                current,
                ..
            },
        ..
    }) = &s.pending
    else {
        panic!("expected the copy's new targets, got {:?}", s.pending);
    };
    assert_eq!(current, &vec![Target::Player(P1)]);
    let d = described(&s);
    assert_eq!(d.text, "Choose new targets for the copy of Tweeze");
    assert_eq!(
        d.detail.as_deref(),
        Some("It targets your opponent; you may keep that target.")
    );
    // The request says what an answer may leave as it is (115.7d).
    let request = queries::request(&s).unwrap();
    assert!(
        matches!(&request.asked, queries::Asked::Targets { keep: Some(k), .. } if k == current),
        "{request:?}"
    );
    let copy_targets = |s: &GameState| s.stack.last().map(|e| e.targets.clone());
    let before = copy_targets(&s);
    let kept = act(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: current.clone(),
        },
    );
    assert_eq!(kept.pending, None);
    assert_eq!(queries::pending_description(&kept), None);
    assert_eq!(copy_targets(&kept), before);
    assert_eq!(copy_targets(&kept), Some(vec![Target::Player(P1)]));
    assert_state_readable("Tweeze copy", &s);
}

/// Rule 701.9: Tweeze's "you may discard a card" says what's asked, from
/// the spell.
#[test]
fn optional_discard_is_described_from_its_spell() {
    let s = tweeze_copied();
    let s = act(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Player(P1)],
        },
    );
    let s = resolve_top(&s);
    let d = described(&s);
    assert_eq!(d.source.as_deref(), Some("Tweeze"));
    assert_eq!(d.text, "Discard a card");
    assert!(
        labels(&s).is_empty(),
        "cards are chosen, not labelled options"
    );
}

/// Rules 603.5 / 608.2d: a "you may" is described by the clause after
/// "may", from the trigger's source; option 0 is no, 1 yes.
#[test]
fn optional_is_described_by_its_clause_with_no_and_yes() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[FOUNTAINPORT_BELL])
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOUNTAINPORT_BELL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let d = described(&s);
    assert_eq!(d.source.as_deref(), Some("Fountainport Bell"));
    assert_eq!(
        d.text,
        "Search your library for a basic land card, reveal it, then shuffle and put that card on top."
    );
    assert_eq!(labels(&s), ["No", "Yes"]);
    // Shown yes first; option 1 is still the yes.
    assert_eq!(queries::choice_order(&s), [1, 0]);
    assert_eq!(shown(&s), ["Yes", "No"]);
}

/// The labels in the order a client shows them (`queries::choice_order`).
fn shown(s: &GameState) -> Vec<String> {
    let labels = labels(s);
    queries::choice_order(s)
        .into_iter()
        .map(|i| labels[i].clone())
        .collect()
}

/// Rule 614.12: "you may pay 2 life; if you don't, it enters tapped" shows
/// paying first, as option 1 (a yes/no-shaped choice reads yes first).
#[test]
fn pay_life_or_enter_tapped_shows_paying_first() {
    let s = Scenario::new().hand(P0, &[GODLESS_SHRINE]).build();
    let s = play_land(&s, P0, &GODLESS_SHRINE);
    assert_eq!(labels(&s), ["Enter tapped", "Pay 2 life"]);
    assert_eq!(shown(&s), ["Pay 2 life", "Enter tapped"]);
    // Answering option 1 still pays.
    let paid = option(&s, P0, 1);
    assert_eq!(paid.player(P0).life, 18);
}

/// Rule 508.1: declaring attackers is described.
#[test]
fn declare_attackers_is_described() {
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).build();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(described(&s).text, "Declare attackers");
}

/// No decision, no description.
#[test]
fn no_description_without_a_decision() {
    let s = Scenario::new().build();
    assert_eq!(queries::pending_description(&s), None);
}

/// Rule 701.22a: a scry says how many.
#[test]
fn scry_is_described_with_its_number() {
    let spell = CardDefinition::sorcery(OracleId::new("test-scry-2"), "Test Scry", "{0}")
        .spell(vec![], Effect::Scry(Amount::Fixed(2)));
    let s = Scenario::new()
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .card_in_hand(P0, spell)
        .build();
    let id = *s.player(P0).hand.last().unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(described(&s).text, "Scry 2");
}

/// Rules 700.2 / 603.3c: a modal trigger's modes are offered by their
/// lines of the card's text.
#[test]
fn trigger_mode_prompt_offers_each_mode_by_its_text() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WARREN_WARLEADER])
        .build();
    let leader = s.find_on_battlefield(P0, &WARREN_WARLEADER).unwrap();
    let s = attack(&s, P0, &[leader], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let p = described(&s);
    assert_eq!(p.source.as_deref(), Some("Warren Warleader"));
    assert_eq!(p.text, "Choose a mode for the ability of Warren Warleader");
    assert_eq!(
        labels(&s),
        [
            "Create a 1/1 white Rabbit creature token that's tapped and attacking.",
            "Attacking creatures you control get +1/+1 until end of turn.",
        ]
    );
}

/// Rule 700.2e: the opponent choosing a spell's mode is offered its modes;
/// `cast_info` labels them too.
#[test]
fn spell_mode_chosen_by_an_opponent_is_offered_by_its_text() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 5)
        .hand(P0, &[LIBRARY_OF_LAT_NAM])
        .build();
    let id = s.find_in_hand(P0, &LIBRARY_OF_LAT_NAM).unwrap();
    let modes = [
        "You draw three cards at the beginning of the next turn's upkeep.",
        "You search your library for a card, put that card into your hand, then shuffle.",
    ];
    let info = queries::cast_info(&s, id, false).unwrap();
    assert_eq!(info.mode_labels, modes);
    let s = act(
        &s,
        GameAction::cast(P0, id)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(s.pending.as_ref().map(|d| d.player()), Some(P1));
    let p = described(&s);
    assert_eq!(p.text, "Choose the mode of Library of Lat-Nam");
    assert_eq!(
        p.detail.as_deref(),
        Some("Your opponent is casting it; you choose its mode.")
    );
    assert_eq!(labels(&s), modes);
}

/// Rule 208.2b: "it becomes your choice of ..." offers each option in words.
#[test]
fn becomes_choice_offers_each_option_in_words() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 4)
        .hand(P0, &[PRIMAL_CLAY])
        .build();
    let s = resolve_top(&cast(&s, P0, &PRIMAL_CLAY, vec![], Payment::from_pool()));
    assert_eq!(described(&s).text, "Choose what Primal Clay becomes");
    assert_eq!(
        labels(&s),
        ["3/3", "2/2 with flying", "1/6 Wall with defender"]
    );
    // Options that aren't a yes/no show in option order.
    assert_eq!(queries::choice_order(&s), [0, 1, 2]);
}

/// `board_view` gives counters and keywords in words, and whether a
/// creature is summoning sick (rules 122.1, 302.6).
#[test]
fn board_view_names_counters_keywords_and_summoning_sickness() {
    let s = Scenario::new().battlefield(P0, &[SERRA_ANGEL]).build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let mut s = s;
    let o = s.objects.get_mut(&angel).unwrap();
    o.counters.insert(CounterKind::PlusOnePlusOne, 2);
    o.summoning_sick = true;
    let view = queries::board_view(&s);
    let v = &view[&angel.0];
    assert_eq!(v.keyword_names, ["flying", "vigilance"]);
    assert_eq!(
        v.counters,
        [queries::CounterView {
            label: "+1/+1".into(),
            count: 2
        }]
    );
    assert!(v.summoning_sick);
    assert_eq!(v.face_down, None);
}

/// Rule 500.1: the step and its phase in words.
#[test]
fn turn_view_names_the_step_and_phase() {
    let s = Scenario::new().step(Step::FirstStrikeCombatDamage).build();
    let t = queries::turn_view(&s);
    assert_eq!(t.step_name, "first-strike combat damage step");
    assert_eq!(t.phase_name, "combat phase");
}

/// Rules 700.3 / 406.3: a choice of piles says what becomes of each (one
/// turned face up, the other left as it is), with each pile labelled.
#[test]
fn pile_choice_says_what_becomes_of_each_pile() {
    let s = Scenario::new()
        .hand(P0, &[HOSTILE_NEGOTIATIONS])
        .library(
            P0,
            &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOSTILE_NEGOTIATIONS,
        vec![],
        Payment::from_pool(),
    ));
    let d = described(&s);
    assert_eq!(d.text, "Choose a pile");
    assert_eq!(
        d.detail.as_deref(),
        Some("The chosen pile is turned face up; the other stays where it is.")
    );
    assert_eq!(labels(&s), ["First pile", "Second pile"]);
}

/// Rules 608.2d / 613.1: a choice between two "becomes" effects labels each
/// option by what it makes the permanent (Mercurial Transformation's Frog
/// or Octopus), so the options read apart.
#[test]
fn becomes_options_are_labelled_by_what_the_permanent_becomes() {
    let s = Scenario::new()
        .hand(P0, &[MERCURIAL_TRANSFORMATION])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERCURIAL_TRANSFORMATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(
        labels(&s),
        [
            "Target loses all abilities and becomes a blue Frog creature with base power and toughness 1/1 until end of turn",
            "Target loses all abilities and becomes a blue Octopus creature with base power and toughness 4/4 until end of turn",
        ]
    );
}

/// Rules 122.6 / 608.2d: Dramatist's Puppet's choice for each kind of
/// counter labels both options: put another counter of that kind, or
/// remove one.
#[test]
fn put_or_remove_a_counter_options_are_both_labelled() {
    let s = Scenario::new()
        .hand(P0, &[DRAMATISTS_PUPPET])
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAMATISTS_PUPPET,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(
        labels(&s),
        [
            "Put a +1/+1 counter on target",
            "Remove a +1/+1 counter from target"
        ]
    );
}

/// Every decision reads as one form of request (`queries::request`): who
/// answers, the words, and what may be answered. (In a debug build `apply`
/// checks each answer of every test against it.)
#[test]
fn a_scry_is_a_request_for_some_of_the_cards_looked_at() {
    let spell = CardDefinition::sorcery(OracleId::new("test-scry"), "Test Scry", "{0}")
        .spell(vec![], Effect::scry(2));
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .library(P0, &[FOREST, SERRA_ANGEL, FOREST])
        .build();
    assert_eq!(queries::request(&s), None, "nothing is asked yet");
    let card = s.find_in_hand_named(P0, "Test Scry").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let request = queries::request(&s).unwrap();
    assert_eq!(request.player, P0);
    assert_eq!(request.words, queries::pending_description(&s));
    let looked = s.player(P0).library[..2].to_vec();
    let answer = |objects: &[ObjectId]| GameAction::ChooseObjects {
        player: P0,
        objects: objects.to_vec(),
    };
    assert!(request.asked.allows(&answer(&[])));
    assert!(request.asked.allows(&answer(&[looked[1], looked[0]])));
    assert!(!request.asked.allows(&answer(&[looked[0], looked[0]])));
    assert!(!request.asked.allows(&answer(&s.player(P0).library[2..])));
    assert_eq!(
        request.asked,
        queries::Asked::Objects {
            from: looked,
            min: 0,
            max: 2,
            or_none: false,
            ordered: true,
            limits: vec![],
        }
    );
    // Rule 701.22a: the other player doesn't see which cards they are.
    let seen = queries::request_for(&s, Some(P1)).unwrap();
    assert_eq!(seen.player, P0);
}

/// Rule 704.5j: the legends to choose from look the same, so each comes with
/// what it was before (there already, or not) and whether it's tapped.
#[test]
fn the_legend_rule_tells_its_candidates_apart() {
    let hero = || {
        CardDefinition::creature(OracleId::new("test-hero"), "Hero", "{0}", &["Elf"], 1, 1)
            .legendary()
    };
    let spell = |name: &str, targets, effect| {
        CardDefinition::instant(
            OracleId::new(format!("test-{}", name.to_lowercase())),
            name,
            "{0}",
        )
        .spell(targets, effect)
    };
    let notes = |s: &GameState| {
        let Some(Decision::LegendRule { candidates, .. }) = &s.pending else {
            panic!("expected the legend rule, got {:?}", s.pending);
        };
        let notes = described(s).notes;
        let about: Vec<_> = notes.iter().map(|n| n.object).collect();
        assert_eq!(&about, candidates);
        notes.into_iter().map(|n| n.text).collect::<Vec<_>>()
    };
    let play = |s: &GameState, name: &str, targets: Vec<Target>| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, targets, Payment::default()).unwrap())
    };
    let mut s = Scenario::new()
        .permanent(P0, hero())
        .permanent(P1, hero())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, hero())
        .card_in_hand(P0, hero())
        .card_in_hand(
            P0,
            spell(
                "Steal",
                vec![TargetSpec::permanent()],
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            ),
        )
        .card_in_hand(
            P0,
            spell(
                "Mimic",
                vec![TargetSpec::creature(), TargetSpec::creature()],
                Effect::BecomeCopy {
                    what: Objects::Target(0),
                    of: Objects::Target(1),
                    except: CopyExceptions::default(),
                    keep_this_ability: false,
                    until_end_of_turn: false,
                },
            ),
        )
        .build();
    let hero_of = |s: &GameState, player| {
        let mut heroes = s
            .permanents()
            .filter(|o| o.controller == player && o.card.name == "Hero");
        heroes.next().unwrap().id
    };
    let mine = hero_of(&s, P0);
    s.object_mut(mine).unwrap().tapped = true;

    let entered = play(&s, "Hero", vec![]);
    assert_eq!(
        notes(&entered),
        ["Already on the battlefield, tapped", "Just entered"]
    );
    // The one that entered first this turn was there when the next one did.
    let Some(Decision::LegendRule { candidates, .. }) = &entered.pending else {
        unreachable!()
    };
    let again = play(&choose(&entered, P0, vec![candidates[1]]), "Hero", vec![]);
    assert_eq!(
        notes(&again),
        ["Already on the battlefield", "Just entered"]
    );

    let theirs = Target::Object(hero_of(&s, P1));
    let mut stolen = notes(&play(&s, "Steal", vec![theirs]));
    stolen.sort();
    assert_eq!(
        stolen,
        [
            "Already on the battlefield, tapped",
            "You just gained control of it"
        ]
    );

    let bears = Target::Object(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    let mut copied = notes(&play(&s, "Mimic", vec![bears, Target::Object(mine)]));
    copied.sort();
    assert_eq!(
        copied,
        ["Already on the battlefield, tapped", "Just became Hero"]
    );
}

/// Rules 119.4 / 118.12a: a cost of a number of life says the number, both
/// as one amount of "any amount of life" and as one of two costs.
#[test]
fn a_cost_of_life_says_how_much() {
    let asks = |cost: ResolutionCost| {
        let spell = CardDefinition::sorcery(OracleId::new("test-toll"), "Test Toll", "{0}").spell(
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost,
                then: None,
                otherwise: None,
            },
        );
        let s = Scenario::new().life(P0, 3).card_in_hand(P0, spell).build();
        let spell = s.find_in_hand_named(P0, "Test Toll").unwrap();
        let s = cast_from(&s, P0, spell, vec![], Payment::default()).unwrap();
        labels(&resolve_top(&s))
    };
    assert_eq!(
        asks(ResolutionCost::AnyAmountOfLife),
        ["Pay 1 life", "Pay 2 life", "Pay 3 life", "Don't pay"]
    );
    let amount = Amount::Fixed(2);
    let two = || {
        vec![
            ResolutionCost::ManaAmount {
                amount: amount.clone(),
            },
            ResolutionCost::Life {
                amount: amount.clone(),
            },
        ]
    };
    assert_eq!(
        asks(ResolutionCost::OneOf(two())),
        ["Pay {2}", "Pay 2 life", "Don't pay"]
    );
}

/// Rules 700.2b / 700.2d: a modal ability that can't take every mode any
/// more (one is chosen, or has no target) still says what each option left
/// is, and that it may stop.
#[test]
fn the_modes_left_to_choose_keep_their_words() {
    let gain = |n: i32| (vec![], Effect::gain_life(n));
    let mut each = Ability::triggered_modal(
        Trigger::this_enters(),
        None,
        vec![gain(1), gain(2), gain(3)],
        false,
    )
    .choosing_up_to();
    if let Ability::Triggered(t) = &mut each {
        t.choose = 3;
    }
    let herald = CardDefinition::creature(
        OracleId::new("test-herald"),
        "Test Herald",
        "{0}",
        &["Bird"],
        1,
        1,
    )
    .with_ability(each.with_text("When this creature enters, choose any number —\n• You gain 1 life.\n• You gain 2 life.\n• You gain 3 life."));
    let s = Scenario::new().card_in_hand(P0, herald).build();
    let card = s.find_in_hand_named(P0, "Test Herald").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let offered = |s: &GameState| -> Vec<String> {
        let labels = labels(s);
        let order = queries::choice_order(s);
        order.iter().map(|o| labels[*o].clone()).collect()
    };
    let all = [
        "You gain 1 life.",
        "You gain 2 life.",
        "You gain 3 life.",
        "No more modes",
    ];
    assert_eq!(offered(&s), all);
    let s = option(&s, P0, 1);
    assert_eq!(offered(&s), [all[0], all[2], all[3]]);
    assert_state_readable("one mode chosen", &s);
}
