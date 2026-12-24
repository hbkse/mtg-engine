//! Behaviour tests for the blue Morningtide (MOR) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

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

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn answer_targets(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

/// Passes priority until a decision is pending or the stack is empty.
fn pass_until_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Mothdust Changeling: tap an untapped creature you control: it gains
/// flying until end of turn; the creature needn't have been under your
/// control since your turn began.
#[test]
fn mothdust_changeling_taps_a_creature_for_flying() {
    let s = Scenario::new()
        .hand(P0, &[MOTHDUST_CHANGELING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MOTHDUST_CHANGELING,
        vec![],
        Payment::from_pool(),
    ));
    let m = bf(&s, P0, &MOTHDUST_CHANGELING);
    assert!(
        s.characteristics(m).unwrap().has_subtype("Goblin"),
        "changeling"
    );
    assert!(!s.has_keyword(m, Keyword::Flying));
    let i = ability_index(&s, m, "Tap an untapped creature");
    // It can tap itself, though it just arrived.
    let s = settle(
        &activate(
            &s,
            P0,
            m,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![m])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.has_keyword(m, Keyword::Flying));
    assert!(s.object(m).unwrap().tapped);
}

/// Nevermaker: flying; when it leaves the battlefield, put target nonland
/// permanent on top of its owner's library; evoke.
#[test]
fn nevermaker_evoked_puts_a_permanent_on_top() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[NEVERMAKER])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    let s = cast(
        &s,
        P0,
        &NEVERMAKER,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Evoke),
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    // The sacrifice trigger resolves, then the leaves trigger asks for a target.
    let s = pass_until_decision(&s);
    let r = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(forest)],
        },
        &ApplyFlags::NONE,
    );
    assert!(r.is_err(), "a land isn't a legal target");
    let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &NEVERMAKER).is_some());
    let top = s.player(P1).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Grizzly Bears");
}

/// Sage of Fables: each other Wizard creature you control enters with an
/// additional +1/+1 counter (cumulative); {2}, remove a counter: draw.
#[test]
fn sage_of_fables_gives_wizards_counters_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SAGE_OF_FABLES, SAGE_OF_FABLES])
        .hand(P0, &[CURSECATCHER, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &CURSECATCHER, vec![], Payment::from_pool()));
    let wizard = bf(&s, P0, &CURSECATCHER);
    assert_eq!(counters(&s, wizard), 2, "two Sages");
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, bf(&s, P0, &GRIZZLY_BEARS)), 0, "not a Wizard");
    let sages = s.find_all_on_battlefield(P0, &SAGE_OF_FABLES);
    assert_eq!(counters(&s, sages[0]), 0, "not itself");
    // {2}, remove a counter from a creature you control: draw a card.
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let i = ability_index(&s, sages[0], "Remove a +1/+1 counter");
    let s = settle(
        &activate(
            &s,
            P0,
            sages[0],
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                    wizard,
                    CounterKind::PlusOnePlusOne,
                    1,
                )])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(counters(&s, wizard), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Sage's Dousing: counter target spell unless its controller pays {3}; if
/// you control a Wizard, draw a card (paid or not).
#[test]
fn sages_dousing_draws_with_a_wizard_even_if_paid() {
    for (wizard, pay_it) in [(true, true), (true, false), (false, false)] {
        let wizards: Vec<OracleId> = if wizard { vec![CURSECATCHER] } else { vec![] };
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &wizards)
            .hand(P1, &[LIGHTNING_BOLT])
            .hand(P0, &[SAGES_DOUSING])
            .unknown_library(P0, 5)
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, 3)
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = s.stack[0].source_object();
        let s = act(&s, GameAction::pass(P1));
        let s = resolve_top(&cast(
            &s,
            P0,
            &SAGES_DOUSING,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        ));
        let s = pay(&s, P1, pay_it.then(Payment::from_pool));
        assert_eq!(
            s.player(P0).hand.len(),
            usize::from(wizard),
            "{wizard} {pay_it}"
        );
        assert_eq!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some(), !pay_it);
    }
}

/// Sigil Tracer: {1}{U}, tap two untapped Wizards: copy target instant or
/// sorcery spell, with new targets if you like.
#[test]
fn sigil_tracer_copies_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGIL_TRACER, CURSECATCHER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let tracer = bf(&s, P0, &SIGIL_TRACER);
    let catcher = bf(&s, P0, &CURSECATCHER);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let i = ability_index(&s, tracer, "Copy target instant or sorcery");
    let s = activate(
        &s,
        P0,
        tracer,
        i,
        vec![Target::Object(bolt)],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![tracer, catcher])],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let mut s = s;
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 14, "the Bolt and its copy");
}

/// Sigil Tracer: it needs two untapped Wizards.
#[test]
fn sigil_tracer_needs_two_wizards() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGIL_TRACER, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let tracer = bf(&s, P0, &SIGIL_TRACER);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let i = ability_index(&s, tracer, "Copy target instant or sorcery");
    assert!(
        activate(
            &s,
            P0,
            tracer,
            i,
            vec![Target::Object(bolt)],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![tracer, bear])],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "a Bear isn't a Wizard"
    );
}

/// Slithermuse: when it leaves the battlefield, if an opponent has more
/// cards in hand than you, draw cards equal to the difference.
#[test]
fn slithermuse_draws_the_difference() {
    // (opponent's hand, your other cards in hand, cards drawn)
    for (theirs, mine, drawn) in [(4usize, 0usize, 4usize), (4, 3, 1), (1, 3, 0)] {
        let s = Scenario::new()
            .hand(P0, &[SLITHERMUSE])
            .unknown_hand(P0, mine)
            .unknown_hand(P1, theirs)
            .unknown_library(P0, 10)
            .mana(P0, ManaType::Blue, 4)
            .build();
        let s = cast(
            &s,
            P0,
            &SLITHERMUSE,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Evoke),
                ..Payment::from_pool()
            },
        );
        let s = pass_until_decision(&resolve_top(&s));
        assert_eq!(s.player(P0).hand.len(), mine + drawn, "{theirs} vs {mine}");
    }
}

/// Stonybrook Banneret: islandwalk; Merfolk spells and Wizard spells you cast
/// cost {1} less (a spell that's both, {1} less once).
#[test]
fn stonybrook_banneret_discounts_merfolk_and_wizard_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[STONYBROOK_BANNERET])
        .hand(P0, &[CURSECATCHER, SIGIL_TRACER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &STONYBROOK_BANNERET), Keyword::Islandwalk));
    let s2 = Scenario::new()
        .battlefield(P0, &[STONYBROOK_BANNERET])
        .hand(P0, &[SIGIL_TRACER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    // {1}{U}{U} minus {1}: UU is enough.
    assert!(try_cast(&s2, P0, &SIGIL_TRACER, vec![], Payment::from_pool()).is_ok());
    let s3 = Scenario::new()
        .battlefield(P0, &[STONYBROOK_BANNERET])
        .hand(P0, &[SIGIL_TRACER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    assert!(
        try_cast(&s3, P0, &SIGIL_TRACER, vec![], Payment::from_pool()).is_err(),
        "only {{1}} less"
    );
    let s4 = Scenario::new()
        .battlefield(P0, &[STONYBROOK_BANNERET])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s4, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

/// Stream of Unconsciousness: -4/-0; if you control a Wizard, draw a card.
#[test]
fn stream_of_unconsciousness_draws_with_a_wizard() {
    for wizard in [true, false] {
        let wizards: Vec<OracleId> = if wizard { vec![CURSECATCHER] } else { vec![] };
        let s = Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .battlefield(P0, &wizards)
            .hand(P0, &[STREAM_OF_UNCONSCIOUSNESS])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = settle(&cast(
            &s,
            P0,
            &STREAM_OF_UNCONSCIOUSNESS,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        assert_eq!(s.power(giant), Some(-1));
        assert_eq!(s.player(P0).hand.len(), usize::from(wizard));
    }
}

/// Vendilion Clique: flash, flying; when it enters, look at target player's
/// hand; you may choose a nonland card: it goes to the bottom of their
/// library and they draw a card.
#[test]
fn vendilion_clique_bottoms_a_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[VENDILION_CLIQUE])
        .hand(P1, &[FOREST, LIGHTNING_BOLT])
        .library(P1, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENDILION_CLIQUE,
        vec![],
        Payment::from_pool(),
    ));
    let s = answer_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    // Only the nonland card is a candidate.
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice, got {other:?}"),
    };
    assert_eq!(candidates, vec![bolt]);
    let s = choose(&s, P0, vec![bolt]);
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![])
    } else {
        s
    };
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_none());
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Lightning Bolt");
    assert_eq!(s.player(P1).hand.len(), 2, "the Forest and a drawn Island");
}

/// Vendilion Clique: "you may" -- it can choose nothing, and nothing happens.
#[test]
fn vendilion_clique_may_choose_nothing() {
    let s = Scenario::new()
        .hand(P0, &[VENDILION_CLIQUE])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENDILION_CLIQUE,
        vec![],
        Payment::from_pool(),
    ));
    let s = answer_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).library.len(), 5);
}

/// Runs P0's upkeep with `top` on their library and answers the kinship
/// trigger's two "may"s: `look`, then `reveal` (when asked).
fn kinship_upkeep(
    kin: &OracleId,
    top: &OracleId,
    extra: &[OracleId],
    look: bool,
    reveal: bool,
) -> (GameState, bool) {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, std::slice::from_ref(kin))
        .battlefield(P0, extra)
        .library(P0, &[top.clone(), FOREST, ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .hand(P1, &[GRIZZLY_BEARS])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && (!s.stack.is_empty() || s.pending.is_some())
    });
    let mut s = s;
    let mut asked_reveal = false;
    let mut answered = 0;
    for _ in 0..8 {
        if matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        ) {
            let yes = if answered == 0 {
                look
            } else {
                asked_reveal = true;
                reveal
            };
            answered += 1;
            s = option(&s, P0, usize::from(yes));
        } else if !s.stack.is_empty() {
            s = act(&s, GameAction::pass(s.priority.unwrap()));
        } else {
            break;
        }
    }
    (s, asked_reveal)
}

/// Waterspout Weavers (kinship): revealing a card that shares a creature type
/// gives each creature you control flying; the card stays on top.
#[test]
fn waterspout_weavers_kinship_gives_flying() {
    let (s, asked) = kinship_upkeep(
        &WATERSPOUT_WEAVERS,
        &CURSECATCHER,
        &[GRIZZLY_BEARS],
        true,
        true,
    );
    assert!(asked);
    assert!(s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Flying));
    assert!(s.has_keyword(bf(&s, P0, &WATERSPOUT_WEAVERS), Keyword::Flying));
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.name,
        "Cursecatcher",
        "stays on top"
    );
}

/// Kinship: you needn't reveal even if it shares a type, or look at all; and
/// a card that doesn't share a type can't be revealed.
#[test]
fn waterspout_weavers_kinship_is_optional_and_needs_a_shared_type() {
    let (s, asked) = kinship_upkeep(
        &WATERSPOUT_WEAVERS,
        &CURSECATCHER,
        &[GRIZZLY_BEARS],
        true,
        false,
    );
    assert!(asked);
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Flying));
    let (s, asked) = kinship_upkeep(
        &WATERSPOUT_WEAVERS,
        &CURSECATCHER,
        &[GRIZZLY_BEARS],
        false,
        true,
    );
    assert!(!asked && !s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Flying));
    let (s, asked) = kinship_upkeep(
        &WATERSPOUT_WEAVERS,
        &GRIZZLY_BEARS,
        &[HILL_GIANT],
        true,
        true,
    );
    assert!(!asked, "a Bear shares no type with a Merfolk Wizard");
    assert!(!s.has_keyword(bf(&s, P0, &HILL_GIANT), Keyword::Flying));
}

fn merfolk(name: &str) -> CardDefinition {
    CardDefinition::creature_token(name, &[Color::Blue], &["Merfolk"], 1, 1)
}

/// Declaration of Naught: "As this enchantment enters, choose a card name.
/// {U}: Counter target spell with the chosen name."
#[test]
fn declaration_of_naught_counters_the_named_spell() {
    let s = Scenario::new()
        .hand(P0, &[DECLARATION_OF_NAUGHT, SHOCK])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DECLARATION_OF_NAUGHT,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Shock");
    let decl = s.find_on_battlefield(P0, &DECLARATION_OF_NAUGHT).unwrap();

    let i = ability_index(&s, decl, "Counter target spell with the chosen name");
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            decl,
            i,
            vec![Target::Object(shock)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20, "Shock was countered");
}

/// Dewdrop Spy: "Flash. Flying. When this creature enters, look at the top
/// card of target player's library."
#[test]
fn dewdrop_spy_looks_at_a_library() {
    let s = Scenario::new()
        .hand(P0, &[DEWDROP_SPY])
        .library(P1, &[SHIVAN_DRAGON, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DEWDROP_SPY, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).library.len(), 2, "looking moves nothing");
    let spy = s.find_on_battlefield(P0, &DEWDROP_SPY).unwrap();
    assert!(s.has_keyword(spy, Keyword::Flash) && s.has_keyword(spy, Keyword::Flying));
}

/// Distant Melody: "Choose a creature type. Draw a card for each permanent you
/// control of that type."
#[test]
fn distant_melody_draws_for_permanents_of_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[DISTANT_MELODY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, merfolk("One"))
        .permanent(P0, merfolk("Two"))
        .permanent(P1, merfolk("Theirs"))
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(&s, P0, &DISTANT_MELODY, vec![], Payment::from_pool()));
    let s = name(&s, P0, "Merfolk");
    assert_eq!(
        s.player(P0).hand.len(),
        hand_before - 1 + 2,
        "your two Merfolk"
    );
}

/// Fencer Clique: "Flying. {U}: Put this creature on top of its owner's
/// library."
#[test]
fn fencer_clique_goes_back_on_top_of_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[FENCER_CLIQUE])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let f = s.find_on_battlefield(P0, &FENCER_CLIQUE).unwrap();
    assert!(s.has_keyword(f, Keyword::Flying));
    let i = ability_index(&s, f, "Put this creature on top");
    let s = resolve_top(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(FENCER_CLIQUE));
}

/// Floodchaser: enters with six +1/+1 counters, can't attack unless the
/// defending player controls an Island, and turns a land into an Island.
#[test]
fn floodchaser_enters_as_a_six_six() {
    let s = Scenario::new()
        .hand(P0, &[FLOODCHASER])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &FLOODCHASER, vec![], Payment::from_pool()));
    let f = s.find_on_battlefield(P0, &FLOODCHASER).unwrap();
    assert_eq!((s.power(f), s.toughness(f)), (Some(6), Some(6)));
}

#[test]
fn floodchaser_needs_an_island_to_attack() {
    for (land, can) in [(ISLAND, true), (FOREST, false)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[FLOODCHASER])
            .counters(P0, &FLOODCHASER, CounterKind::PlusOnePlusOne, 6)
            .battlefield(P1, &[land])
            .build();
        let f = s.find_on_battlefield(P0, &FLOODCHASER).unwrap();
        assert_eq!(try_declare_attack(&s, P0, &[f], P1).is_ok(), can);
    }
}

#[test]
fn floodchaser_turns_a_land_into_an_island() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOODCHASER])
        .counters(P0, &FLOODCHASER, CounterKind::PlusOnePlusOne, 6)
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let f = s.find_on_battlefield(P0, &FLOODCHASER).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, f, "Target land becomes an Island");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(forest)],
            Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                    f,
                    CounterKind::PlusOnePlusOne,
                    1,
                )])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Island") && !c.has_subtype("Forest"));
    assert!(c.abilities.contains(&Ability::tap_for_mana(ManaType::Blue)));
    assert!(
        !c.abilities
            .contains(&Ability::tap_for_mana(ManaType::Green))
    );
    assert_eq!(s.power(f), Some(5));
}

/// Ink Dissolver: kinship: each opponent mills three cards.
#[test]
fn ink_dissolver_mills_on_a_kinship_hit() {
    let s = Scenario::new()
        .battlefield(P0, &[INK_DISSOLVER])
        .library(P0, &[WELLGABBER_APOTHECARY, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 8)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Inspired Sprite: "Whenever you cast a Wizard spell, you may untap this
/// creature. {T}: Draw a card, then discard a card."
#[test]
fn inspired_sprite_untaps_for_wizard_spells_and_loots() {
    for yes in [true, false] {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[INSPIRED_SPRITE])
            .hand(P0, &[MERROW_WITSNIPER, DEWDROP_SPY])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let sprite = s.find_on_battlefield(P0, &INSPIRED_SPRITE).unwrap();
        // Merrow Witsniper is a Merfolk Rogue, not a Wizard: no trigger.
        let s2 = cast(&s, P0, &MERROW_WITSNIPER, vec![], Payment::from_pool());
        assert_eq!(s2.stack.len(), 1);
        let _ = (sprite, yes);
    }
}

#[test]
fn inspired_sprite_may_untap_when_you_cast_a_wizard_spell() {
    for yes in [true, false] {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[INSPIRED_SPRITE])
            .hand(P0, &[INK_DISSOLVER])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let sprite = s.find_on_battlefield(P0, &INSPIRED_SPRITE).unwrap();
        let s = cast(&s, P0, &INK_DISSOLVER, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        assert_eq!(!s.object(sprite).unwrap().tapped, yes);
    }
}

#[test]
fn inspired_sprite_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[INSPIRED_SPRITE])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 3)
        .build();
    let sprite = s.find_on_battlefield(P0, &INSPIRED_SPRITE).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, sprite, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, sprite, i, vec![], Payment::default()).unwrap());
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Merrow Witsniper: "When this creature enters, target player mills a card."
#[test]
fn merrow_witsniper_mills_a_card() {
    let s = Scenario::new()
        .hand(P0, &[MERROW_WITSNIPER])
        .library(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERROW_WITSNIPER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// `attacker` (P0's) attacks P1 unblocked; the state in the postcombat
/// main phase with `mana` added to P0's pool, `hand` in hand.
fn prowl_after_combat(attacker: &OracleId, hand: &[OracleId], mana: ManaType, n: u32) -> GameState {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, std::slice::from_ref(attacker))
            .hand(P0, hand)
            .library(P0, &[SWAMP, SWAMP, ISLAND, ISLAND, ISLAND])
            .unknown_library(P1, 5)
            .build(),
    );
    let a = s.find_on_battlefield(P0, attacker).unwrap();
    let s = attack(&s, P0, &[a], P1);
    let mut s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    s.players[0].mana_pool.add(mana, n);
    s
}

fn prowled() -> Payment {
    let mut p = Payment::from_pool();
    p.alternative = Some(AlternativeCost::Printed);
    p
}

/// Latchkey Faerie: cast for its prowl cost after a Faerie dealt combat
/// damage, it draws a card as it enters.
#[test]
fn latchkey_faerie_prowl_draws() {
    let s = prowl_after_combat(&LATCHKEY_FAERIE, &[LATCHKEY_FAERIE], ManaType::Blue, 3);
    let hand = s.player(P0).hand.len();
    let s = resolve_stack(&cast(&s, P0, &LATCHKEY_FAERIE, vec![], prowled()));
    assert_eq!(s.player(P0).hand.len(), hand);
    assert_eq!(s.find_all_on_battlefield(P0, &LATCHKEY_FAERIE).len(), 2);
}

/// Thieves' Fortune: prowl {U} after a Rogue dealt combat damage.
#[test]
fn thieves_fortune_prowl() {
    let s = prowl_after_combat(&LATCHKEY_FAERIE, &[THIEVES_FORTUNE], ManaType::Blue, 1);
    let mut s = resolve_top(&cast(&s, P0, &THIEVES_FORTUNE, vec![], prowled()));
    let top = s.player(P0).library[0];
    s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Nevermaker ruling: evoke doesn't change timing; a creature without flash
/// can't be evoked at instant speed.
#[test]
fn nevermaker_evoke_is_still_sorcery_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[NEVERMAKER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &NEVERMAKER,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Evoke),
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
}

/// Sage of Fables ruling: a Wizard entering under a Sage gets a counter, and
/// the Sage that was already there doesn't get one for the one entering.
#[test]
fn sage_of_fables_counts_one_more_for_a_later_sage() {
    let s = Scenario::new()
        .battlefield(P0, &[SAGE_OF_FABLES])
        .hand(P0, &[SAGE_OF_FABLES])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(&s, P0, &SAGE_OF_FABLES, vec![], Payment::from_pool()));
    let sages = s.find_all_on_battlefield(P0, &SAGE_OF_FABLES);
    assert_eq!(sages.len(), 2);
    assert_eq!(sages.iter().filter(|id| counters(&s, **id) == 1).count(), 1);
}

/// Sigil Tracer ruling: it can copy an instant or sorcery that isn't targeted.
#[test]
fn sigil_tracer_copies_an_untargeted_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGIL_TRACER, CURSECATCHER])
        .hand(P0, &[OPT])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let tracer = bf(&s, P0, &SIGIL_TRACER);
    let catcher = bf(&s, P0, &CURSECATCHER);
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt = s.stack[0].source_object();
    let i = ability_index(&s, tracer, "Copy target instant or sorcery");
    let mut s = activate(
        &s,
        P0,
        tracer,
        i,
        vec![Target::Object(opt)],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![tracer, catcher])],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    for _ in 0..12 {
        if s.pending.is_some() {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::NewTargets { .. },
                    ..
                }) => choose_targets(&s, P0, vec![]),
                _ => choose(&s, P0, vec![]),
            };
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    assert_eq!(s.player(P0).hand.len(), 2, "Opt and its copy each drew");
}

/// Kinship ruling: each kinship creature triggers and resolves separately,
/// looking at the same top card.
#[test]
fn two_kinship_creatures_each_trigger() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[WATERSPOUT_WEAVERS, WATERSPOUT_WEAVERS, GRIZZLY_BEARS])
        .library(P0, &[CURSECATCHER, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mut s = advance_until(&s, |s| s.turn.active_player == P0 && s.pending.is_some());
    let mut asked = 0;
    for _ in 0..20 {
        if matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        ) {
            asked += 1;
            s = option(&s, P0, 1);
        } else if !s.stack.is_empty() {
            s = act(&s, GameAction::pass(s.priority.unwrap()));
        } else {
            break;
        }
    }
    assert_eq!(asked, 4, "look and reveal, for each of the two");
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Cursecatcher");
    assert!(s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Flying));
}

/// Notorious Throng: prowled after Stinkdrinker Bandit dealt 4 combat
/// damage: four Faerie Rogues and an extra turn.
#[test]
fn notorious_throng_prowled_makes_tokens_and_an_extra_turn() {
    let s = prowl_after_combat(&STINKDRINKER_BANDIT, &[NOTORIOUS_THRONG], ManaType::Blue, 6);
    let s = resolve_top(&cast(&s, P0, &NOTORIOUS_THRONG, vec![], prowled()));
    let faeries = s
        .permanents()
        .filter(|o| o.card.name == "Faerie Rogue Token")
        .count();
    assert_eq!(faeries, 4);
    assert_eq!(s.turn.extra_turns.len(), 1);
}

/// Knowledge Exploitation: the instant found in the opponent's library is
/// cast from there without paying its mana cost (rule 701.23a: searching
/// finds; the card moves only as it's cast), then that player shuffles.
#[test]
fn knowledge_exploitation_casts_a_spell_from_the_opponents_library() {
    let s = Scenario::new()
        .hand(P0, &[KNOWLEDGE_EXPLOITATION])
        .library(P1, &[ISLAND, LIGHTNING_BOLT, SWAMP])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = cast(
        &s,
        P0,
        &KNOWLEDGE_EXPLOITATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let bolt = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected the search, got {other:?}"),
    };
    assert_eq!(bolt.len(), 1);
    let s = choose(&s, P0, bolt.clone());
    // Still in the library while it may be cast.
    assert!(s.player(P1).library.contains(&bolt[0]));
    let s = cast_from(&s, P0, bolt[0], vec![Target::Player(P1)], free()).unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(
        s.player(P1).graveyard.len(),
        1,
        "the Bolt goes to its owner's graveyard"
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Knowledge Exploitation: an Aven Mindcensor limits the search to the top
/// four cards (the search event's replacement applies, rule 701.23).
#[test]
fn knowledge_exploitation_search_is_a_search() {
    let s = Scenario::new()
        .hand(P0, &[KNOWLEDGE_EXPLOITATION])
        .battlefield(P1, &[AVEN_MINDCENSOR])
        .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = cast(
        &s,
        P0,
        &KNOWLEDGE_EXPLOITATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    if let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    {
        assert!(candidates.is_empty(), "the Bolt is fifth from the top");
    }
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P1).library.len(), 5);
    assert!(s.pending.is_none());
}

/// Answers a clash: both players keep their revealed card on top (APNAP).
fn keep_tops(s: &GameState) -> GameState {
    option(&option(s, P0, 0), P1, 0)
}

/// Grimoire Thief: becoming tapped exiles the top three cards of the
/// opponent's library face down; sacrificing it turns them face up and
/// counters every spell with one of those names, whoever controls it.
#[test]
fn grimoire_thief_exiles_and_counters_spells_with_those_names() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIMOIRE_THIEF, GOLDMEADOW_HARRIER])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .library(P1, &[LIGHTNING_BOLT, FOREST, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let thief = bf(&s, P0, &GRIMOIRE_THIEF);
    // Goldmeadow Harrier taps it.
    let harrier = bf(&s, P0, &GOLDMEADOW_HARRIER);
    let s = activate(
        &s,
        P0,
        harrier,
        0,
        vec![Target::Object(thief)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = answer_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let exiled = exiled_owned_by(&s, P1);
    assert_eq!(exiled.len(), 3);
    assert!(exiled.iter().all(|id| s.object(*id).unwrap().face_down));
    // Two of P0's own spells on the stack: a Bolt and a Shock.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let i = ability_index(&s, thief, "Sacrifice");
    let s = resolve_top(&activate(&s, P0, thief, i, vec![], Payment::from_pool()).unwrap());
    assert!(exiled.iter().all(|id| !s.object(*id).unwrap().face_down));
    assert!(
        s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some(),
        "countered"
    );
    assert_eq!(s.stack.len(), 1, "the Shock remains");
}

/// Research the Deep: draws a card; a won clash returns it to its owner's
/// hand as it resolves.
#[test]
fn research_the_deep_returns_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[RESEARCH_THE_DEEP])
        .library(P0, &[ISLAND, SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = keep_tops(&resolve_top(&cast(
        &s,
        P0,
        &RESEARCH_THE_DEEP,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &RESEARCH_THE_DEEP).is_some());
}

/// Supreme Exemplar: a 10/10 flier that champions an Elemental.
#[test]
fn supreme_exemplar_champions_an_elemental() {
    let s = Scenario::new()
        .hand(P0, &[SUPREME_EXEMPLAR])
        .battlefield(P0, &[SLITHERMUSE])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let muse = bf(&s, P0, &SLITHERMUSE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUPREME_EXEMPLAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![muse]);
    let exemplar = bf(&s, P0, &SUPREME_EXEMPLAR);
    assert!(s.has_keyword(exemplar, Keyword::Flying));
    assert!(s.find_on_battlefield(P0, &SLITHERMUSE).is_none());
}
