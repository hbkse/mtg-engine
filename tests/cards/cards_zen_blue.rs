//! Behaviour tests for the blue Zendikar (ZEN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Living Tsunami: "At the beginning of your upkeep, sacrifice this
/// creature unless you return a land you control to its owner's hand."
#[test]
fn living_tsunami_returns_a_land_or_is_sacrificed() {
    let at_upkeep = |lands: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[LIVING_TSUNAMI])
            .battlefield(P0, lands)
            .step(Step::Untap)
            .unknown_library(P0, 5)
            .build();
        resolve_top(&advance_until(&s, |s| !s.stack.is_empty()))
    };
    let s = at_upkeep(&[ISLAND]);
    let s = option(&s, P0, 0);
    let s = match &s.pending {
        Some(_) => {
            let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
            choose(&s, P0, vec![island])
        }
        None => s,
    };
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &LIVING_TSUNAMI).is_some());
    let s = at_upkeep(&[]);
    assert!(s.find_on_battlefield(P0, &LIVING_TSUNAMI).is_none());
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn kicked() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

/// Sphinx of Lost Truths: draws three on entering, then discards three
/// unless it was kicked (the trigger always happens).
#[test]
fn sphinx_of_lost_truths_kicked_keeps_the_cards() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[SPHINX_OF_LOST_TRUTHS])
            .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
            .mana(P0, ManaType::Blue, 4)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = setup();
    let t = resolve_top(&cast(&s, P0, &SPHINX_OF_LOST_TRUTHS, vec![], kicked()));
    let t = settle(&t);
    assert!(t.pending.is_none());
    assert_eq!(t.player(P0).hand.len(), 3);
    assert!(t.player(P0).graveyard.is_empty());
    let sphinx = bf(&t, P0, &SPHINX_OF_LOST_TRUTHS);
    assert!(t.has_keyword(sphinx, Keyword::Flying));
    assert_eq!((t.power(sphinx), t.toughness(sphinx)), (Some(3), Some(5)));
    // Unkicked: draw three, then discard three of the hand.
    let t = resolve_top(&cast(
        &setup(),
        P0,
        &SPHINX_OF_LOST_TRUTHS,
        vec![],
        Payment::from_pool(),
    ));
    let t = settle(&t);
    // Exactly three cards in hand: the discard has no choice to make.
    assert!(t.pending.is_none());
    assert!(t.player(P0).hand.is_empty());
    assert_eq!(t.player(P0).graveyard.len(), 3);
}

/// Summoner's Bane: counters a creature spell and its caster (you) gets a
/// 2/2 blue Illusion; a noncreature spell isn't a legal target.
#[test]
fn summoners_bane_counters_and_makes_an_illusion() {
    let setup = |card: OracleId| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[SUMMONERS_BANE])
            .hand(P1, std::slice::from_ref(&card))
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 4)
            .mana(P1, ManaType::Red, 4)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let targets = if card == LIGHTNING_BOLT {
            vec![Target::Object(bears)]
        } else {
            vec![]
        };
        let s = cast(&s, P1, &card, targets, Payment::from_pool());
        act(&s, GameAction::pass(P1))
    };
    let s = setup(HILL_GIANT);
    let giant = spell_at(&s, 0);
    let t = resolve_stack(&cast(
        &s,
        P0,
        &SUMMONERS_BANE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(t.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let illusions: Vec<_> = t
        .permanents()
        .filter(|o| o.card.name == "Illusion Token")
        .map(|o| (o.controller, o.id))
        .collect();
    assert_eq!(illusions.len(), 1);
    assert_eq!(illusions[0].0, P0);
    assert_eq!(
        (t.power(illusions[0].1), t.toughness(illusions[0].1)),
        (Some(2), Some(2))
    );
    let s = setup(LIGHTNING_BOLT);
    let bolt = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &SUMMONERS_BANE,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Tempest Owl: flying; kicked, it taps up to three target permanents; an
/// unkicked Owl has no trigger.
#[test]
fn tempest_owl_kicked_taps_three_permanents() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS, FOREST])
        .hand(P0, &[TEMPEST_OWL])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let ids: Vec<ObjectId> = ["Grizzly Bears", "Hill Giant", "Savannah Lions", "Forest"]
        .iter()
        .map(|n| {
            s.permanents()
                .find(|o| o.card.name == *n)
                .map(|o| o.id)
                .unwrap()
        })
        .collect();
    let t = resolve_top(&cast(&s, P0, &TEMPEST_OWL, vec![], kicked()));
    // Four targets is too many.
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: ids.iter().map(|i| Target::Object(*i)).collect()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = settle(&choose_targets(
        &t,
        P0,
        ids[..3].iter().map(|i| Target::Object(*i)).collect(),
    ));
    let tapped = |s: &GameState, id: ObjectId| s.object(id).unwrap().tapped;
    assert!(ids[..3].iter().all(|i| tapped(&t, *i)));
    assert!(!tapped(&t, ids[3]));
    let owl = bf(&t, P0, &TEMPEST_OWL);
    assert!(t.has_keyword(owl, Keyword::Flying));
    // Unkicked: nothing is tapped.
    let t = resolve_top(&cast(&s, P0, &TEMPEST_OWL, vec![], Payment::from_pool()));
    assert!(t.pending.is_none() && t.stack.is_empty());
    assert!(ids.iter().all(|i| !tapped(&t, *i)));
}

/// Trapfinder's Trick: the target player reveals their hand and discards
/// every Trap card, and only those.
#[test]
fn trapfinders_trick_discards_only_traps() {
    let s = Scenario::new()
        .hand(P0, &[TRAPFINDERS_TRICK])
        .hand(P1, &[ARROW_VOLLEY_TRAP, WHIPLASH_TRAP, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &TRAPFINDERS_TRICK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).hand.len(), 1);
    assert!(t.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(t.find_in_graveyard(P1, &ARROW_VOLLEY_TRAP).is_some());
    assert!(t.find_in_graveyard(P1, &WHIPLASH_TRAP).is_some());
}

/// Trapmaker's Snare: search for a Trap card only.
#[test]
fn trapmakers_snare_finds_a_trap() {
    let s = Scenario::new()
        .hand(P0, &[TRAPMAKERS_SNARE])
        .library(
            P0,
            &[GRIZZLY_BEARS, WHIPLASH_TRAP, ARROW_VOLLEY_TRAP, FOREST],
        )
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &TRAPMAKERS_SNARE,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    assert_eq!(candidates.len(), 2);
    let whiplash = find_in_library(&t, P0, &WHIPLASH_TRAP).unwrap();
    let t = choose(&t, P0, vec![whiplash]);
    assert!(t.find_in_hand(P0, &WHIPLASH_TRAP).is_some());
    assert!(t.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

/// Umara Raptor: a +1/+1 counter (may) when it or another Ally enters, not
/// for a non-Ally.
#[test]
fn umara_raptor_grows_with_allies() {
    let s = Scenario::new()
        .hand(P0, &[UMARA_RAPTOR, ONDU_CLERIC, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let t = settle(&cast(&s, P0, &UMARA_RAPTOR, vec![], Payment::from_pool()));
    let raptor = bf(&t, P0, &UMARA_RAPTOR);
    assert!(t.has_keyword(raptor, Keyword::Flying));
    // It entered as a 1/1; the optional counter is pending.
    assert_eq!(t.power(raptor), Some(1));
    let t = settle(&option(&t, P0, 1));
    assert_eq!((t.power(raptor), t.toughness(raptor)), (Some(2), Some(2)));
    // A non-Ally entering: nothing.
    let u = settle(&cast(&t, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(u.pending.is_none());
    assert_eq!(u.power(raptor), Some(2));
    // Another Ally: the Raptor gets another counter (decline Cleric's gain).
    let mut v = settle(&cast(&t, P0, &ONDU_CLERIC, vec![], Payment::from_pool()));
    for _ in 0..4 {
        if v.pending.is_some() {
            v = settle(&option(&v, P0, 1));
        }
    }
    assert_eq!(v.power(raptor), Some(3));
}

/// Whiplash Trap: {U} only if an opponent had two or more creatures enter
/// this turn; returns two target creatures.
#[test]
fn whiplash_trap_needs_two_opposing_entries() {
    let setup = |casts: usize| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .battlefield(P0, &[HILL_GIANT])
            .hand(P0, &[WHIPLASH_TRAP])
            .mana(P0, ManaType::Blue, 1)
            .mana(P1, ManaType::Green, 2)
            .mana(P1, ManaType::White, 1)
            .build();
        let mut s = s;
        for card in [GRIZZLY_BEARS, SAVANNAH_LIONS].iter().take(casts) {
            s = resolve_top(&cast(&s, P1, card, vec![], Payment::from_pool()));
        }
        act(&s, GameAction::pass(P1))
    };
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let s = setup(1);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &WHIPLASH_TRAP,
            vec![Target::Object(giant), Target::Object(bears)],
            alt.clone()
        )
        .is_err()
    );
    let s = setup(2);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let t = resolve_top(
        &try_cast(
            &s,
            P0,
            &WHIPLASH_TRAP,
            vec![Target::Object(bears), Target::Object(lions)],
            alt,
        )
        .expect("the alternative cost is allowed"),
    );
    assert!(t.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(t.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let _ = giant;
}

/// Windrider Eel: flying; landfall gives +2/+2 until end of turn (a
/// non-land entering doesn't).
#[test]
fn windrider_eel_grows_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[WINDRIDER_EEL])
        .hand(P0, &[ISLAND])
        .build();
    let eel = bf(&s, P0, &WINDRIDER_EEL);
    assert!(s.has_keyword(eel, Keyword::Flying));
    assert_eq!((s.power(eel), s.toughness(eel)), (Some(2), Some(2)));
    let t = settle(&play_land(&s, P0, &ISLAND));
    assert_eq!((t.power(eel), t.toughness(eel)), (Some(4), Some(4)));
}

// ----- Aether Figment to Sphinx of Jwar Isle -----

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn counters(s: &GameState, id: ObjectId, name: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::Named(name.into()))
        .copied()
        .unwrap_or(0)
}

/// Aether Figment: can't be blocked; kicked, it enters with two +1/+1 counters.
#[test]
fn aether_figment_is_unblockable_and_kicker_adds_counters() {
    let s = Scenario::new()
        .hand(P0, &[AETHER_FIGMENT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let plain = resolve_top(&cast(&s, P0, &AETHER_FIGMENT, vec![], Payment::from_pool()));
    let figment = on_battlefield(&plain, P0, &AETHER_FIGMENT);
    assert_eq!(
        (plain.power(figment), plain.toughness(figment)),
        (Some(1), Some(1))
    );
    let kicked = resolve_top(&cast(
        &s,
        P0,
        &AETHER_FIGMENT,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 1 }],
            ..Payment::from_pool()
        },
    ));
    let figment = on_battlefield(&kicked, P0, &AETHER_FIGMENT);
    assert_eq!(
        (kicked.power(figment), kicked.toughness(figment)),
        (Some(3), Some(3))
    );

    let s = Scenario::new()
        .battlefield(P0, &[AETHER_FIGMENT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let figment = on_battlefield(&s, P0, &AETHER_FIGMENT);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[figment], P1);
    let s = to_declare_blockers(&s);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: figment,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());
}

/// Archive Trap: {0} only if an opponent searched their library this turn;
/// target opponent mills thirteen.
#[test]
fn archive_trap_is_free_after_an_opponent_searches() {
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let setup = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P1, &[ARMILLARY_SPHERE])
            .hand(P0, &[ARCHIVE_TRAP])
            .library(P1, &[FOREST; 20])
            .library(P0, &[FOREST; 4])
            .mana(P1, ManaType::Colorless, 2)
            .build()
    };
    let s = setup();
    let card = s.find_in_hand(P0, &ARCHIVE_TRAP).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        cast_from(&s, P0, card, vec![Target::Player(P1)], alt.clone()).is_err(),
        "nobody searched yet"
    );
    let s = setup();
    let sphere = on_battlefield(&s, P1, &ARMILLARY_SPHERE);
    let i = ability_index(&s, sphere, "basic land");
    let s = resolve_top(&activate(&s, P1, sphere, i, vec![], Payment::from_pool()).unwrap());
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice { player, .. }) => choose(&s, player, vec![]),
        _ => s,
    };
    let s = act(&s, GameAction::pass(P1));
    let card = s.find_in_hand(P0, &ARCHIVE_TRAP).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Player(P1)], alt).unwrap());
    assert_eq!(s.player(P1).library.len(), 7, "thirteen milled");
    assert_eq!(s.player(P1).graveyard.len(), 14);
}

/// Archmage Ascension: a quest counter at an end step when you drew two or more
/// cards; with six counters a draw can become a search.
#[test]
fn archmage_ascension_counts_and_tutors() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHMAGE_ASCENSION])
        .hand(P0, &[ANCESTRAL_RECALL])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let ascension = on_battlefield(&s, P0, &ARCHMAGE_ASCENSION);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(counters(&s, ascension, "quest"), 1);

    // One card drawn isn't enough.
    let s = Scenario::new()
        .battlefield(P0, &[ARCHMAGE_ASCENSION])
        .hand(P0, &[BRAINBITE])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRAINBITE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = through_end_step(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());

    // Six counters: the draw may be replaced by a search.
    let s = Scenario::new()
        .battlefield(P0, &[ARCHMAGE_ASCENSION])
        .counters(
            P0,
            &ARCHMAGE_ASCENSION,
            CounterKind::Named("quest".into()),
            6,
        )
        .hand(P0, &[BRAINBITE])
        .library(P0, &[FOREST, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &BRAINBITE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Caller of Gales: {1}{U}, {T}: target creature gains flying.
#[test]
fn caller_of_gales_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[CALLER_OF_GALES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let caller = on_battlefield(&s, P0, &CALLER_OF_GALES);
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, caller, "flying");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            caller,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Gomazoa: defender, flying; {T}: it and each creature it's blocking go on top
/// of their owners' libraries and those players shuffle.
#[test]
fn gomazoa_removes_itself_and_what_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GOMAZOA])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let gomazoa = on_battlefield(&s, P0, &GOMAZOA);
    let giant = on_battlefield(&s, P1, &HILL_GIANT);
    assert!(s.has_keyword(gomazoa, Keyword::Defender));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[giant], P0);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: gomazoa,
                attacker: giant,
            }],
        )
        .build(),
    );
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, gomazoa, "owners' libraries");
    let s = resolve_top(&activate(&s, P0, gomazoa, i, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &GOMAZOA).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(s.player(P1).library.len(), 5);

    // Not blocking: only Gomazoa goes.
    let s = Scenario::new()
        .battlefield(P0, &[GOMAZOA])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let gomazoa = on_battlefield(&s, P0, &GOMAZOA);
    let i = ability_index(&s, gomazoa, "owners' libraries");
    let s = resolve_top(&activate(&s, P0, gomazoa, i, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &GOMAZOA).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).library.len(), 4);
}

/// Hedron Crab: landfall, target player mills three cards.
#[test]
fn hedron_crab_mills_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[HEDRON_CRAB])
        .hand(P0, &[FOREST])
        .library(P1, &[FOREST; 10])
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 7);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Ior Ruin Expedition: landfall quest counters; remove three and sacrifice:
/// draw two cards.
#[test]
fn ior_ruin_expedition_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[IOR_RUIN_EXPEDITION])
        .counters(
            P0,
            &IOR_RUIN_EXPEDITION,
            CounterKind::Named("quest".into()),
            3,
        )
        .library(P0, &[FOREST; 4])
        .build();
    let exp = on_battlefield(&s, P0, &IOR_RUIN_EXPEDITION);
    let i = ability_index(&s, exp, "Draw two");
    let s = resolve_top(&activate(&s, P0, exp, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &IOR_RUIN_EXPEDITION).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[IOR_RUIN_EXPEDITION])
        .hand(P0, &[ISLAND])
        .build();
    let exp = on_battlefield(&s, P0, &IOR_RUIN_EXPEDITION);
    let s = play_land(&s, P0, &ISLAND);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(counters(&s, exp, "quest"), 1);
}

/// Lethargy Trap: {U} only with three or more attackers; attackers get -3/-0.
#[test]
fn lethargy_trap_shrinks_attackers() {
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let setup = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[ISLAND])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, LLANOWAR_ELVES])
            .hand(P0, &[LETHARGY_TRAP])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build()
    };
    let go = |n: usize| {
        let s = setup();
        let ids = [
            on_battlefield(&s, P1, &HILL_GIANT),
            on_battlefield(&s, P1, &GRIZZLY_BEARS),
            on_battlefield(&s, P1, &LLANOWAR_ELVES),
        ];
        let s = to_declare_attackers(&s);
        let s = attack(&s, P1, &ids[..n], P0);
        let s = act(&s, GameAction::pass(P1));
        let id = s.find_in_hand(P0, &LETHARGY_TRAP).unwrap();
        let isle = on_battlefield(&s, P0, &ISLAND);
        let s = activate_for_mana(&s, P0, isle, 0, Payment::default(), ManaType::Blue).unwrap();
        (cast_from(&s, P0, id, vec![], alt.clone()), ids)
    };
    let (r, ids) = go(3);
    let s = resolve_top(&r.unwrap());
    assert_eq!(s.power(ids[0]), Some(0), "3 - 3");
    assert_eq!(s.power(ids[1]), Some(-1));
    assert!(go(2).0.is_err(), "only two attackers");
}

/// Lorthos, the Tidemaker: attacking, you may pay {8} to tap up to eight
/// permanents, which then don't untap during their controllers' next untap steps.
#[test]
fn lorthos_freezes_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[LORTHOS_THE_TIDEMAKER])
        .battlefield(P0, &[FOREST; 8])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let lorthos = on_battlefield(&s, P0, &LORTHOS_THE_TIDEMAKER);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let giant = on_battlefield(&s, P1, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[lorthos], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(giant)]);
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    let mut s = s;
    for f in forests {
        s = activate_for_mana(&s, P0, f, 0, Payment::default(), ManaType::Green).unwrap();
    }
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert!(s.object(bears).unwrap().tapped, "stays tapped");
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Draw);
    assert!(!s.object(bears).unwrap().tapped);
}

/// Merfolk Seastalkers: islandwalk; {2}{U}: tap target creature without flying.
#[test]
fn merfolk_seastalkers_walk_islands_and_tap_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_SEASTALKERS])
        .battlefield(P1, &[ISLAND, GRIZZLY_BEARS, SERRA_ANGEL])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let seastalkers = on_battlefield(&s, P0, &MERFOLK_SEASTALKERS);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[seastalkers], P1);
    let s = to_declare_blockers(&s);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: seastalkers,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "islandwalk");

    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_SEASTALKERS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let seastalkers = on_battlefield(&s, P0, &MERFOLK_SEASTALKERS);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let angel = on_battlefield(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, seastalkers, "Tap target");
    assert!(
        activate(
            &s,
            P0,
            seastalkers,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "flying"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            seastalkers,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

/// Merfolk Wayfinder: flying; reveal the top three, Islands to hand, the rest
/// to the bottom.
#[test]
fn merfolk_wayfinder_finds_islands() {
    let s = Scenario::new()
        .hand(P0, &[MERFOLK_WAYFINDER])
        .library(P0, &[ISLAND, FOREST, ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERFOLK_WAYFINDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    let way = on_battlefield(&s, P0, &MERFOLK_WAYFINDER);
    assert!(s.has_keyword(way, Keyword::Flying));
}

/// Mindbreak Trap: free if one opponent cast three or more spells this turn;
/// exiles any number of target spells.
#[test]
fn mindbreak_trap_exiles_spells() {
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let setup = |spells: usize| {
        let mut hand = vec![SHOCK; 3];
        hand.truncate(spells);
        Scenario::new()
            .active_player(P1)
            .hand(P1, &hand)
            .hand(P0, &[MINDBREAK_TRAP])
            .mana(P1, ManaType::Red, 3)
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build()
    };
    let cast_all = |s: GameState, n: usize| {
        let mut s = s;
        for _ in 0..n {
            s = cast(
                &s,
                P1,
                &SHOCK,
                vec![Target::Player(P0)],
                Payment::from_pool(),
            );
        }
        s
    };
    let s = cast_all(setup(3), 3);
    let first = spell_at(&s, 0);
    let second = spell_at(&s, 1);
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_in_hand(P0, &MINDBREAK_TRAP).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            id,
            vec![Target::Object(first), Target::Object(second)],
            alt.clone(),
        )
        .unwrap(),
    );
    assert_eq!(s.exile.len(), 2, "two Shocks exiled");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18, "the third Shock still resolved");

    let s = cast_all(setup(2), 2);
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_in_hand(P0, &MINDBREAK_TRAP).unwrap();
    assert!(
        cast_from(&s, P0, id, vec![], alt).is_err(),
        "only two spells"
    );
}

/// Quest for Ancient Secrets: a quest counter (optional) when a card is put into
/// your graveyard from anywhere; five and a sacrifice shuffle a graveyard back.
#[test]
fn quest_for_ancient_secrets_shuffles_a_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_ANCIENT_SECRETS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let quest = on_battlefield(&s, P0, &QUEST_FOR_ANCIENT_SECRETS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(counters(&s, quest, "quest"), 1);

    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_ANCIENT_SECRETS])
        .counters(
            P0,
            &QUEST_FOR_ANCIENT_SECRETS,
            CounterKind::Named("quest".into()),
            5,
        )
        .graveyard(P1, &[SERRA_ANGEL, SHOCK])
        .library(P1, &[FOREST; 2])
        .build();
    let quest = on_battlefield(&s, P0, &QUEST_FOR_ANCIENT_SECRETS);
    let i = ability_index(&s, quest, "shuffles");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            quest,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P1).library.len(), 4);
}

/// Roil Elemental: landfall, you may gain control of target creature for as long
/// as you control Roil Elemental.
#[test]
fn roil_elemental_steals_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[ROIL_ELEMENTAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let roil = on_battlefield(&s, P0, &ROIL_ELEMENTAL);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let s = play_land(&s, P0, &FOREST);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    // Roil Elemental leaves: control returns.
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(roil)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &ROIL_ELEMENTAL).is_some());
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

/// Sea Gate Loremaster: {T}: draw a card for each Ally you control (itself too).
#[test]
fn sea_gate_loremaster_draws_for_each_ally() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SEA_GATE_LOREMASTER, SEASCAPE_AERIALIST, GRIZZLY_BEARS],
        )
        .library(P0, &[FOREST; 6])
        .build();
    let loremaster = on_battlefield(&s, P0, &SEA_GATE_LOREMASTER);
    let i = ability_index(&s, loremaster, "Ally");
    let s = resolve_top(&activate(&s, P0, loremaster, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Seascape Aerialist: when it or another Ally enters, Allies you control may
/// gain flying until end of turn.
#[test]
fn seascape_aerialist_gives_allies_flying() {
    let s = Scenario::new()
        .hand(P0, &[SEASCAPE_AERIALIST])
        .battlefield(P0, &[SEA_GATE_LOREMASTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let loremaster = on_battlefield(&s, P0, &SEA_GATE_LOREMASTER);
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEASCAPE_AERIALIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.has_keyword(loremaster, Keyword::Flying));
    assert!(s.has_keyword(on_battlefield(&s, P0, &SEASCAPE_AERIALIST), Keyword::Flying));
    assert!(!s.has_keyword(bears, Keyword::Flying), "not an Ally");
}

/// Shoal Serpent: defender; a land entering lets it attack that turn.
#[test]
fn shoal_serpent_loses_defender_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[SHOAL_SERPENT])
        .hand(P0, &[FOREST])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let serpent = on_battlefield(&s, P0, &SHOAL_SERPENT);
    assert!(s.has_keyword(serpent, Keyword::Defender));
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    assert!(!s.has_keyword(serpent, Keyword::Defender));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[serpent], P1).is_ok());
}

/// Sky Ruin Drake and Sphinx of Jwar Isle: flying (and shroud, looking at the
/// top card).
#[test]
fn sky_ruin_drake_and_sphinx_of_jwar_isle() {
    let s = Scenario::new()
        .battlefield(P0, &[SKY_RUIN_DRAKE, SPHINX_OF_JWAR_ISLE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let drake = on_battlefield(&s, P0, &SKY_RUIN_DRAKE);
    let sphinx = on_battlefield(&s, P0, &SPHINX_OF_JWAR_ISLE);
    assert!(s.has_keyword(drake, Keyword::Flying));
    assert_eq!((s.power(drake), s.toughness(drake)), (Some(2), Some(5)));
    assert!(s.has_keyword(sphinx, Keyword::Flying));
    assert!(s.has_keyword(sphinx, Keyword::Shroud));
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(sphinx)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Rulings ---------------------------------------------------------------

/// Archmage Ascension (ruling): with six quest counters, each draw of a
/// "draw three" is replaced or not on its own: the first becomes a search,
/// the other two are ordinary draws.
#[test]
fn zba_archmage_ascension_replaces_each_draw_separately() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHMAGE_ASCENSION])
        .counters(
            P0,
            &ARCHMAGE_ASCENSION,
            CounterKind::Named("quest".into()),
            6,
        )
        .hand(P0, &[ANCESTRAL_RECALL])
        .library(P0, &[ISLAND, ISLAND, SERRA_ANGEL, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    // The first draw: search instead, for the Serra Angel.
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![angel]);
    // The next two: draw.
    let mut s = s;
    for _ in 0..2 {
        assert!(s.pending.is_some(), "each draw is asked about");
        s = option(&s, P0, 0);
    }
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Roil Elemental (ruling; 611.2b): if it has left the battlefield before
/// its landfall ability resolves, you don't gain control of the creature
/// at all.
#[test]
fn zba_roil_elemental_gone_before_resolution_steals_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[ROIL_ELEMENTAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let roil = on_battlefield(&s, P0, &ROIL_ELEMENTAL);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let s = play_land(&s, P0, &FOREST);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(roil)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &ROIL_ELEMENTAL).is_some());
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = option(&s, P0, 1);
    }
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

/// Lethargy Trap: it can be paid for normally with three attackers too.
#[test]
fn lethargy_trap_can_be_paid_normally() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[LETHARGY_TRAP])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let ids = [
        on_battlefield(&s, P1, &HILL_GIANT),
        on_battlefield(&s, P1, &GRIZZLY_BEARS),
        on_battlefield(&s, P1, &LLANOWAR_ELVES),
    ];
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &ids, P0);
    let s = act(&s, GameAction::pass(P1));
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Island")
        .map(|o| o.id)
        .collect();
    let mut s = s;
    for l in lands {
        s = activate_for_mana(&s, P0, l, 0, Payment::default(), ManaType::Blue).unwrap();
    }
    let s = resolve_top(&cast(&s, P0, &LETHARGY_TRAP, vec![], Payment::from_pool()));
    assert_eq!(s.power(ids[0]), Some(0));
}

/// Merfolk Wayfinder: with fewer than three cards in the library, it reveals
/// them all.
#[test]
fn merfolk_wayfinder_with_a_short_library() {
    let s = Scenario::new()
        .hand(P0, &[MERFOLK_WAYFINDER])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERFOLK_WAYFINDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        1,
        "the Forest went to the bottom"
    );
}

/// Quest for Ancient Secrets: a token isn't a card (rule 108.2b).
#[test]
fn quest_for_ancient_secrets_ignores_tokens() {
    let token = CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 1, 1)
        .also_type(CardType::Land);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[QUEST_FOR_ANCIENT_SECRETS])
        .permanent(P0, token)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(s.object(token).is_none(), "it died");
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Quest for Ancient Secrets: a copy of a spell isn't a card either (rule
/// 707.10): Shock and Twincast, not the copy.
#[test]
fn quest_for_ancient_secrets_ignores_copies_of_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_ANCIENT_SECRETS])
        .hand(P0, &[SHOCK, TWINCAST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let quest = on_battlefield(&s, P0, &QUEST_FOR_ANCIENT_SECRETS);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = Target::Object(s.stack[0].source_object());
    let mut s = cast(&s, P0, &TWINCAST, vec![shock], Payment::from_pool());
    for _ in 0..20 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, P0, 1),
            Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            None if s.stack.is_empty() => break,
            None => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(counters(&s, quest, "quest"), 2);
}
