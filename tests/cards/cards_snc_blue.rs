//! Streets of New Capenna, blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Undercover Operative: entering as a copy of a creature you control, it
/// gets a shield counter; as a copy of an opponent's, it doesn't.
#[test]
fn undercover_operative_copies_with_a_shield_counter_if_you_control_it() {
    let s = Scenario::new()
        .hand(P0, &[UNDERCOVER_OPERATIVE])
        .battlefield(P0, &[ISLAND; 4])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNDERCOVER_OPERATIVE,
        vec![],
        Payment::tap(&islands),
    ));
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));

    let mine = choose(&s, P0, vec![cub]);
    let copy = mine
        .find_all_on_battlefield(P0, &BEAR_CUB)
        .into_iter()
        .find(|id| *id != cub)
        .unwrap();
    assert_eq!(
        mine.object(copy).unwrap().counter(&CounterKind::shield()),
        1
    );

    let theirs = choose(&s, P0, vec![angel]);
    let copy = theirs.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(
        theirs.object(copy).unwrap().counter(&CounterKind::shield()),
        0
    );
    assert_eq!(theirs.power(copy), Some(4));
}

/// Brokers Veteran: when it dies, a shield counter goes on a creature you
/// control (not an opponent's).
#[test]
fn brokers_veteran_shields_a_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BROKERS_VETERAN, BEAR_CUB, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MURDER])
        .build();
    let veteran = s.find_on_battlefield(P0, &BROKERS_VETERAN).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(veteran)],
        Payment::tap(&swamps),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only your own creatures"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(cub).unwrap().counter(&CounterKind::shield()), 1);
}

/// Case the Joint: draws two cards.
#[test]
fn case_the_joint_draws_two_and_looks_at_the_tops() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[CASE_THE_JOINT])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND])
        .library(P1, &[SERRA_ANGEL])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CASE_THE_JOINT,
        vec![],
        Payment::tap(&islands),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Cut Your Losses: the target player mills half their library, rounded
/// down.
#[test]
fn cut_your_losses_mills_half_rounded_down() {
    for (library, milled) in [(5, 2), (6, 3)] {
        let s = Scenario::new()
            .battlefield(P0, &[ISLAND; 6])
            .hand(P0, &[CUT_YOUR_LOSSES])
            .unknown_library(P1, library)
            .build();
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let s = resolve_top(&cast(
            &s,
            P0,
            &CUT_YOUR_LOSSES,
            vec![Target::Player(P1)],
            Payment::tap(&islands),
        ));
        assert_eq!(s.player(P1).graveyard.len(), milled);
        assert_eq!(s.player(P1).library.len(), library - milled);
    }
}

/// Echo Inspector: connives when it enters (a +1/+1 counter only if the
/// discarded card was a nonland).
#[test]
fn echo_inspector_connives() {
    for (top, counters) in [(BEAR_CUB, 1), (FOREST, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[ISLAND; 4])
            .hand(P0, &[ECHO_INSPECTOR])
            .library(P0, &[top])
            .build();
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &ECHO_INSPECTOR,
            vec![],
            Payment::tap(&islands),
        )));
        let inspector = s.find_on_battlefield(P0, &ECHO_INSPECTOR).unwrap();
        assert_eq!(
            s.object(inspector)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            counters
        );
        assert_eq!(s.player(P0).graveyard.len(), 1);
    }
}

/// Psionic Snoop: flash, connives when it enters.
#[test]
fn psionic_snoop_connives() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[PSIONIC_SNOOP])
        .library(P0, &[BEAR_CUB])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PSIONIC_SNOOP,
        vec![],
        Payment::tap(&islands),
    )));
    let snoop = s.find_on_battlefield(P0, &PSIONIC_SNOOP).unwrap();
    assert_eq!(s.power(snoop), Some(1));
    assert_eq!(s.toughness(snoop), Some(4));
}

/// Hypnotic Grifter: {3}: connives.
#[test]
fn hypnotic_grifter_connives_for_three() {
    for (discard_nonland, counters) in [(true, 1), (false, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[HYPNOTIC_GRIFTER, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[BEAR_CUB])
            .library(P0, &[FOREST])
            .build();
        let grifter = s.find_on_battlefield(P0, &HYPNOTIC_GRIFTER).unwrap();
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let index = ability_index(&s, grifter, "connives");
        let s =
            resolve_top(&activate(&s, P0, grifter, index, vec![], Payment::tap(&islands)).unwrap());
        let discard = if discard_nonland {
            s.find_in_hand(P0, &BEAR_CUB)
        } else {
            s.find_in_hand(P0, &FOREST)
        }
        .unwrap();
        let s = choose(&s, P0, vec![discard]);
        assert_eq!(
            s.object(grifter)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            counters
        );
    }
}
/// A Little Chat: put one of the top two cards into your hand, the other on
/// the bottom.
#[test]
fn a_little_chat_takes_one_of_the_top_two() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 2])
        .hand(P0, &[A_LITTLE_CHAT])
        .library(P0, &[BEAR_CUB, FOREST, SERRA_ANGEL])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &A_LITTLE_CHAT,
        vec![],
        Payment::tap(&islands),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(
        s.object(bottom).unwrap().card.oracle_id.as_ref(),
        Some(&BEAR_CUB),
        "the other goes to the bottom"
    );
}

/// Errant, Street Artist: copies a spell you control that wasn't cast (a
/// casualty copy), not one that was.
#[test]
fn errant_street_artist_copies_a_spell_that_wasnt_cast() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ERRANT_STREET_ARTIST,
                BEAR_CUB,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .hand(P0, &[A_LITTLE_CHAT])
        .library(P0, &[FOREST; 4])
        .build();
    let errant = s.find_on_battlefield(P0, &ERRANT_STREET_ARTIST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(
        &s,
        P0,
        &A_LITTLE_CHAT,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Casualty(cub)],
            ..Payment::tap(&islands[..2])
        },
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "the spell and its copy");
    let index = ability_index(&s, errant, "Copy target spell");
    let original = s.stack[0].source_object();
    let copy = s.stack[1].source_object();
    assert!(
        activate(
            &s,
            P0,
            errant,
            index,
            vec![Target::Object(original)],
            Payment::tap(&islands[2..]),
        )
        .is_err(),
        "the spell was cast"
    );
    let s = activate(
        &s,
        P0,
        errant,
        index,
        vec![Target::Object(copy)],
        Payment::tap(&islands[2..]),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 3, "a copy of the copy");
}

/// Even the Score: draws X; costs {U}{U}{U} less once an opponent has drawn
/// four cards this turn.
#[test]
fn even_the_score_is_cheaper_after_an_opponent_drew_four() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[ISLAND; 6])
            .hand(P0, &[EVEN_THE_SCORE, PROSPERITY])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let s = position();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let cast_even = |s: &GameState, payment: Payment| {
        apply(
            s,
            GameAction::cast(P0, s.find_in_hand(P0, &EVEN_THE_SCORE).unwrap())
                .x(1)
                .payment(payment)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast_even(&s, Payment::tap(&islands[..1])).is_err(),
        "no discount yet"
    );
    let s = cast_x(
        &s,
        P0,
        &EVEN_THE_SCORE,
        vec![],
        2,
        Payment::tap(&islands[..5]),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "Prosperity and two cards");

    // Four cards drawn by the opponent this turn: only X is paid.
    let s = position();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &PROSPERITY,
        vec![],
        4,
        Payment::tap(&islands[..5]),
    ));
    assert_eq!(s.player(P1).hand.len(), 4);
    let s = resolve_top(&cast_even(&s, Payment::tap(&islands[5..])).unwrap());
    assert_eq!(s.player(P0).hand.len(), 4 + 1);
}

/// Expendable Lackey: from the graveyard, exile it for a Fish, at sorcery
/// speed.
#[test]
fn expendable_lackey_makes_a_fish_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 2])
        .graveyard(P0, &[EXPENDABLE_LACKEY])
        .build();
    let lackey = s.find_in_graveyard(P0, &EXPENDABLE_LACKEY).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let index = ability_index(&s, lackey, "Create a 1/1 blue Fish");
    let s = resolve_top(&activate(&s, P0, lackey, index, vec![], Payment::tap(&islands)).unwrap());
    let fish = s.find_on_battlefield_named(P0, "Fish Token").unwrap();
    assert_eq!(s.power(fish), Some(1));
    assert!(s.find_in_graveyard(P0, &EXPENDABLE_LACKEY).is_none());

    // Not at instant speed.
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 2])
        .graveyard(P0, &[EXPENDABLE_LACKEY])
        .step(Step::BeginningOfCombat)
        .build();
    let lackey = s.find_in_graveyard(P0, &EXPENDABLE_LACKEY).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let index = ability_index(&s, lackey, "Create a 1/1 blue Fish");
    assert!(activate(&s, P0, lackey, index, vec![], Payment::tap(&islands)).is_err());
}

/// Faerie Vandal: grows when you draw your second card each turn.
#[test]
fn faerie_vandal_grows_on_the_second_draw() {
    let play = |spell: OracleId, targets: Vec<Target>| {
        let s = Scenario::new()
            .battlefield(P0, &[FAERIE_VANDAL, ISLAND, ISLAND, ISLAND])
            .hand(P0, std::slice::from_ref(&spell))
            .library(P0, &[FOREST; 4])
            .build();
        let vandal = s.find_on_battlefield(P0, &FAERIE_VANDAL).unwrap();
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let s = cast(&s, P0, &spell, targets, Payment::tap(&islands));
        let mut s = resolve_top(&s);
        while !s.stack.is_empty() || s.pending.is_some() {
            s = match &s.pending {
                Some(_) => keep_all(&s),
                None => resolve_top(&s),
            };
        }
        s.object(vandal)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(play(DIVINATION, vec![]), 1, "two cards drawn");
    assert_eq!(
        play(ANCESTRAL_RECALL, vec![Target::Player(P0)]),
        1,
        "three cards drawn: only the second"
    );
    assert_eq!(play(OPT, vec![]), 0, "one card drawn");
}
/// Ledger Shredder: connives when a player casts their second spell each
/// turn, whoever that player is.
#[test]
fn ledger_shredder_connives_on_a_players_second_spell() {
    // Your own second spell.
    let s = Scenario::new()
        .battlefield(P0, &[LEDGER_SHREDDER, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[BEAR_CUB])
        .build();
    let shredder = s.find_on_battlefield(P0, &LEDGER_SHREDDER).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[..1]),
    );
    assert_eq!(s.stack.len(), 1, "the first spell doesn't trigger it");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[1..]),
    );
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(shredder)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );

    // The opponent's second spell.
    let s = Scenario::new()
        .battlefield(P0, &[LEDGER_SHREDDER])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[BEAR_CUB])
        .active_player(P1)
        .build();
    let shredder = s.find_on_battlefield(P0, &LEDGER_SHREDDER).unwrap();
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::tap(&mountains[..1]),
    );
    assert_eq!(s.stack.len(), 1);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::tap(&mountains[1..]),
    );
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(shredder)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Majestic Metamorphosis: a creature or an artifact becomes a 4/4 Angel
/// artifact creature with flying; draw a card.
#[test]
fn majestic_metamorphosis_makes_a_creature_or_artifact_an_angel() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BEAR_CUB, SOL_RING])
            .hand(P0, &[MAJESTIC_METAMORPHOSIS])
            .library(P0, &[FOREST])
            .build()
    };
    for target in [BEAR_CUB, SOL_RING] {
        let s = position();
        let id = s.find_on_battlefield(P0, &target).unwrap();
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let s = resolve_top(&cast(
            &s,
            P0,
            &MAJESTIC_METAMORPHOSIS,
            vec![Target::Object(id)],
            Payment::tap(&islands),
        ));
        assert_eq!(s.power(id), Some(4));
        assert_eq!(s.toughness(id), Some(4));
        let chars = s.characteristics(id).unwrap();
        assert!(chars.has_type(CardType::Artifact) && chars.has_type(CardType::Creature));
        assert!(chars.has_subtype("Angel"));
        assert!(!chars.has_subtype("Bear"));
        assert!(s.has_keyword(id, Keyword::Flying));
        assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew a card");
    }
    // A land is neither.
    let s = position();
    let sol = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    assert!(
        try_cast(
            &s,
            P0,
            &MAJESTIC_METAMORPHOSIS,
            vec![Target::Object(sol)],
            Payment::tap(&islands),
        )
        .is_err()
    );
}

/// Majestic Metamorphosis, rule 205.1b: "becomes a 4/4 Angel artifact
/// creature" keeps the target's other card types: Darksteel Citadel is
/// still a land.
#[test]
fn majestic_metamorphosis_keeps_an_artifact_lands_land_type() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, DARKSTEEL_CITADEL])
        .hand(P0, &[MAJESTIC_METAMORPHOSIS])
        .library(P0, &[FOREST])
        .build();
    let citadel = s.find_on_battlefield(P0, &DARKSTEEL_CITADEL).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAJESTIC_METAMORPHOSIS,
        vec![Target::Object(citadel)],
        Payment::tap(&islands),
    ));
    let chars = s.characteristics(citadel).unwrap();
    assert!(chars.has_type(CardType::Artifact) && chars.has_type(CardType::Creature));
    assert!(chars.has_type(CardType::Land), "still a land");
    assert!(chars.has_subtype("Angel"));
    assert_eq!(s.power(citadel), Some(4));
}

/// Make Disappear: counter target spell unless its controller pays {2}.
#[test]
fn make_disappear_counters_unless_its_controller_pays_two() {
    let position = || {
        let s = Scenario::new()
            .battlefield(P1, &[FOREST; 4])
            .battlefield(P0, &[ISLAND; 2])
            .hand(P1, &[BEAR_CUB])
            .hand(P0, &[MAKE_DISAPPEAR])
            .active_player(P1)
            .build();
        let forests = s.find_all_on_battlefield(P1, &FOREST);
        let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::tap(&forests[..2]));
        let s = act(&s, GameAction::pass(P1));
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let target = s.stack[0].source_object();
        let s = cast(
            &s,
            P0,
            &MAKE_DISAPPEAR,
            vec![Target::Object(target)],
            Payment::tap(&islands),
        );
        let s = resolve_top(&s);
        (s, forests)
    };
    // Declined: countered.
    let (s, _) = position();
    let s = pay(&s, P1, None);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    // Paid: the spell resolves.
    let (s, forests) = position();
    let s = pay(&s, P1, Some(Payment::tap(&forests[2..])));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Obscura Initiate: {1}{W/B}: gains lifelink until end of turn.
#[test]
fn obscura_initiate_gains_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[OBSCURA_INITIATE, SWAMP, ISLAND])
        .build();
    let initiate = s.find_on_battlefield(P0, &OBSCURA_INITIATE).unwrap();
    let lands = [
        s.find_on_battlefield(P0, &SWAMP).unwrap(),
        s.find_on_battlefield(P0, &ISLAND).unwrap(),
    ];
    assert!(!s.has_keyword(initiate, Keyword::Lifelink));
    let index = ability_index(&s, initiate, "gains lifelink");
    let s = activate(&s, P0, initiate, index, vec![], Payment::tap(&lands)).unwrap();
    let s = resolve_top(&s);
    assert!(s.has_keyword(initiate, Keyword::Lifelink));
}

/// Out of the Way: bounces a nonland permanent an opponent controls and
/// draws; costs {2} less against a green permanent.
#[test]
fn out_of_the_way_is_cheaper_against_green_permanents() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[ISLAND; 4])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, FOREST])
            .hand(P0, &[OUT_OF_THE_WAY])
            .library(P0, &[FOREST])
            .build()
    };
    let s = position();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Green: {1}{U}.
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &OUT_OF_THE_WAY,
        vec![Target::Object(theirs)],
        Payment::tap(&islands[..2]),
    ));
    assert!(s2.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s2.find_in_hand(P0, &FOREST).is_some(), "drew a card");
    // Not green: the full {3}{U}.
    assert!(
        try_cast(
            &s,
            P0,
            &OUT_OF_THE_WAY,
            vec![Target::Object(angel)],
            Payment::tap(&islands[..2]),
        )
        .is_err()
    );
    let s3 = resolve_top(&cast(
        &s,
        P0,
        &OUT_OF_THE_WAY,
        vec![Target::Object(angel)],
        Payment::tap(&islands),
    ));
    assert!(s3.find_in_hand(P1, &SERRA_ANGEL).is_some());
    // Not your own, not a land.
    for bad in [
        s.find_on_battlefield(P0, &BEAR_CUB).unwrap(),
        s.find_on_battlefield(P1, &FOREST).unwrap(),
    ] {
        assert!(
            try_cast(
                &s,
                P0,
                &OUT_OF_THE_WAY,
                vec![Target::Object(bad)],
                Payment::tap(&islands),
            )
            .is_err()
        );
    }
}

/// Rooftop Nuisance: taps the creature, which stays tapped through its
/// controller's next untap step; draw a card.
#[test]
fn rooftop_nuisance_keeps_a_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 3])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ROOFTOP_NUISANCE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROOFTOP_NUISANCE,
        vec![Target::Object(cub)],
        Payment::tap(&islands),
    ));
    assert!(s.object(cub).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw && s.priority.is_some()
    });
    assert!(s.object(cub).unwrap().tapped, "didn't untap");
}

/// Run Out of Town: the owner puts the permanent on the top or bottom of
/// their library, their choice.
#[test]
fn run_out_of_town_lets_the_owner_choose_top_or_bottom() {
    for (choice, on_top) in [(0, true), (1, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[ISLAND; 4])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[RUN_OUT_OF_TOWN])
            .library(P1, &[FOREST, FOREST])
            .build();
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let s = resolve_top(&cast(
            &s,
            P0,
            &RUN_OUT_OF_TOWN,
            vec![Target::Object(cub)],
            Payment::tap(&islands),
        ));
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice {
                player: P1,
                choice: EffectChoice::TopOrBottom { .. },
                ..
            })
        ));
        let s = option(&s, P1, choice);
        let library = &s.player(P1).library;
        assert_eq!(library.len(), 3);
        let id = if on_top { library[0] } else { library[2] };
        assert_eq!(
            s.object(id).unwrap().card.oracle_id.as_ref(),
            Some(&BEAR_CUB)
        );
    }
}
/// Psychic Pickpocket: connives, and when it does, returns up to one
/// target nonland permanent to its owner's hand.
#[test]
fn psychic_pickpocket_bounces_a_nonland_permanent_when_it_connives() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[ISLAND; 5])
            .battlefield(P1, &[SERRA_ANGEL, FOREST])
            .hand(P0, &[PSYCHIC_PICKPOCKET])
            .library(P0, &[FOREST])
            .build()
    };
    let s = position();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PSYCHIC_PICKPOCKET,
        vec![],
        Payment::tap(&islands),
    ));
    // The trigger is put on the stack and resolves: it connives, then the
    // reflexive trigger asks for its target.
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "nonland only"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());

    // Up to one: it may return nothing.
    let s = position();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PSYCHIC_PICKPOCKET,
        vec![],
        Payment::tap(&islands),
    )));
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Security Bypass: the enchanted creature can't be blocked while it
/// attacks alone, and connives when it deals combat damage to a player.
#[test]
fn security_bypass_makes_an_attacker_unblockable_alone_and_connives() {
    for alone in [true, false] {
        let mine: &[OracleId] = if alone {
            &[BEAR_CUB]
        } else {
            &[BEAR_CUB, GRIZZLY_BEARS]
        };
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P0, &[ISLAND; 2])
            .battlefield(P1, &[AIR_ELEMENTAL])
            .hand(P0, &[SECURITY_BYPASS])
            .build();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let wall = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SECURITY_BYPASS,
            vec![Target::Object(cub)],
            Payment::tap(&islands),
        ));
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let mut attackers = vec![cub];
        if !alone {
            attackers.push(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
        }
        let s = attack(&s, P0, &attackers, P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let blocked = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: wall,
                    attacker: cub,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(blocked.is_err(), alone);
    }

    // Combat damage to a player: it connives (a nonland discard grows it).
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, ISLAND, ISLAND])
        .hand(P0, &[SECURITY_BYPASS])
        .library(P0, &[GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SECURITY_BYPASS,
        vec![Target::Object(cub)],
        Payment::tap(&islands),
    ));
    let s = resolve_top(&hit_unblocked(&s, cub));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Sewer Crocodile: {3}{U}: can't be blocked this turn; the ability costs
/// {3} less with five or more mana values among cards in your graveyard.
#[test]
fn sewer_crocodile_is_cheaper_with_five_mana_values_in_the_graveyard() {
    let position = |graveyard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[SEWER_CROCODILE, ISLAND, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[AIR_ELEMENTAL])
            .graveyard(P0, graveyard)
            .step(Step::DeclareAttackers)
            .build()
    };
    // Mana values 0, 1, 2, 4, 5.
    let five = [ISLAND, LIGHTNING_BOLT, BEAR_CUB, HILL_GIANT, SERRA_ANGEL];
    let s = position(&five);
    let croc = s.find_on_battlefield(P0, &SEWER_CROCODILE).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let wall = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let index = ability_index(&s, croc, "can't be blocked");
    let s = attack(&s, P0, &[croc], P1);
    let s = activate(&s, P0, croc, index, vec![], Payment::tap(&islands[..1])).unwrap();
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: wall,
                    attacker: croc,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "can't be blocked"
    );

    // Four values (the Bolt twice doesn't add a fifth): the full cost.
    let four = [
        ISLAND,
        LIGHTNING_BOLT,
        LIGHTNING_BOLT,
        BEAR_CUB,
        SERRA_ANGEL,
    ];
    let s = position(&four);
    let croc = s.find_on_battlefield(P0, &SEWER_CROCODILE).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let index = ability_index(&s, croc, "can't be blocked");
    let s = attack(&s, P0, &[croc], P1);
    assert!(activate(&s, P0, croc, index, vec![], Payment::tap(&islands[..1])).is_err());
    assert!(activate(&s, P0, croc, index, vec![], Payment::tap(&islands)).is_ok());
}

/// Sleep with the Fishes: taps the creature and makes you a Fish when it
/// enters; the creature doesn't untap.
#[test]
fn sleep_with_the_fishes_taps_and_holds_the_creature_down() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 4])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SLEEP_WITH_THE_FISHES])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SLEEP_WITH_THE_FISHES,
        vec![Target::Object(cub)],
        Payment::tap(&islands),
    )));
    assert!(s.object(cub).unwrap().tapped);
    let fish = s.find_on_battlefield_named(P0, "Fish Token").unwrap();
    assert_eq!(s.power(fish), Some(1));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw && s.priority.is_some()
    });
    assert!(s.object(cub).unwrap().tapped, "doesn't untap");
}

/// Slip Out the Back: a +1/+1 counter, and the creature phases out.
#[test]
fn slip_out_the_back_counters_and_phases_out() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, BEAR_CUB])
        .hand(P0, &[SLIP_OUT_THE_BACK])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLIP_OUT_THE_BACK,
        vec![Target::Object(cub)],
        Payment::tap(&[island]),
    ));
    let o = s.object(cub).unwrap();
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 1);
    assert!(o.phased_out.is_some());
}

/// Wingshield Agent: enters with a shield counter; when it attacks, up to
/// one other target creature gains flying.
#[test]
fn wingshield_agent_shields_itself_and_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 3])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[WINGSHIELD_AGENT])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WINGSHIELD_AGENT,
        vec![],
        Payment::tap(&islands),
    ));
    let agent = s.find_on_battlefield(P0, &WINGSHIELD_AGENT).unwrap();
    assert_eq!(s.object(agent).unwrap().counter(&CounterKind::shield()), 1);

    // The agent just entered; from a fresh position it can attack.
    let s = Scenario::new()
        .battlefield(P0, &[WINGSHIELD_AGENT, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let agent = s.find_on_battlefield(P0, &WINGSHIELD_AGENT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let attacked = attack(&s, P0, &[agent], P1);
    assert!(matches!(
        attacked.pending,
        Some(Decision::TriggerTargets { .. })
    ));
    assert!(
        apply(
            &attacked,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(agent)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "another creature"
    );
    let gave = resolve_top(&choose_targets(&attacked, P0, vec![Target::Object(cub)]));
    assert!(gave.has_keyword(cub, Keyword::Flying));
    let none = resolve_top(&choose_targets(&attacked, P0, vec![Target::Unchosen]));
    assert!(!none.has_keyword(cub, Keyword::Flying));
}
/// Public Enemy: all creatures attack the enchanted creature's controller
/// each combat if able.
#[test]
fn public_enemy_makes_every_creature_attack_the_enchanted_creatures_controller() {
    let declare_none = |s: &GameState, player: PlayerId| {
        apply(
            s,
            GameAction::declare_attackers(player, vec![]).build(),
            &ApplyFlags::NONE,
        )
    };
    // Enchanting your own creature: the opponent's creatures must attack you
    // (yours can't attack you, so they're free).
    let mine = |player: PlayerId| {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .attached(P0, &PUBLIC_ENEMY, P0, &BEAR_CUB)
            .active_player(player)
            .step(Step::DeclareAttackers)
            .build()
    };
    let s = mine(P0);
    assert!(declare_none(&s, P0).is_ok(), "your creatures are free");
    let s = mine(P1);
    assert!(declare_none(&s, P1).is_err(), "theirs must attack you");
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    attack(&s, P1, &[giant], P0);

    // Enchanting their creature: your creatures must attack them; theirs
    // can't attack themselves.
    let theirs = |player: PlayerId| {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT])
            .attached(P0, &PUBLIC_ENEMY, P1, &HILL_GIANT)
            .active_player(player)
            .step(Step::DeclareAttackers)
            .build()
    };
    let s = theirs(P0);
    assert!(declare_none(&s, P0).is_err());
    let s = theirs(P1);
    assert!(declare_none(&s, P1).is_ok(), "their creature isn't forced");
}

/// Public Enemy (rule 508.1d): "attack enchanted creature's controller if
/// able" is one requirement, obeyed only by attacking that player. A
/// creature that can attack only that player's planeswalker for free
/// (Propaganda taxes attacking the player) isn't forced to attack at all.
#[test]
fn public_enemy_doesnt_force_an_attack_on_a_planeswalker() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{0}",
        "Gideon",
        3,
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, PROPAGANDA])
        .permanent(P1, walker)
        .attached(P0, &PUBLIC_ENEMY, P1, &HILL_GIANT)
        .step(Step::DeclareAttackers)
        .build();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE,
        )
        .is_ok(),
        "not attacking is allowed"
    );
}

/// Public Enemy: when the enchanted creature dies, draw a card.
#[test]
fn public_enemy_draws_when_the_enchanted_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SWAMP, SWAMP, SWAMP])
        .attached(P0, &PUBLIC_ENEMY, P0, &BEAR_CUB)
        .hand(P0, &[MURDER])
        .library(P0, &[FOREST])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::tap(&swamps),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Reservoir Kraken: at the beginning of each combat, if it's untapped, any
/// opponent may tap an untapped creature they control; if they do, it taps
/// and you create a Fish.
#[test]
fn reservoir_kraken_taps_and_makes_a_fish_when_an_opponent_taps_a_creature() {
    let position = |kraken_tapped: bool, their_creature_tapped: bool| {
        let mut s = Scenario::new();
        s = if kraken_tapped {
            s.battlefield_tapped(P0, &[RESERVOIR_KRAKEN])
        } else {
            s.battlefield(P0, &[RESERVOIR_KRAKEN])
        };
        s = if their_creature_tapped {
            s.battlefield_tapped(P1, &[BEAR_CUB])
        } else {
            s.battlefield(P1, &[BEAR_CUB])
        };
        s.build()
    };
    let to_combat = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
        })
    };
    let fish = |s: &GameState| s.find_on_battlefield_named(P0, "Fish Token");

    // They tap a creature.
    let s = position(false, false);
    let kraken = s.find_on_battlefield(P0, &RESERVOIR_KRAKEN).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&to_combat(&s));
    let s = option(&s, P1, 1);
    // The only untapped creature they control is tapped without asking.
    assert!(s.pending.is_none());
    assert!(s.object(cub).unwrap().tapped);
    assert!(s.object(kraken).unwrap().tapped);
    assert!(fish(&s).is_some());

    // They decline.
    let s = position(false, false);
    let kraken = s.find_on_battlefield(P0, &RESERVOIR_KRAKEN).unwrap();
    let s = resolve_top(&to_combat(&s));
    let s = option(&s, P1, 0);
    assert!(!s.object(kraken).unwrap().tapped);
    assert!(fish(&s).is_none());

    // No untapped creature to tap: nothing happens.
    let s = position(false, true);
    let kraken = s.find_on_battlefield(P0, &RESERVOIR_KRAKEN).unwrap();
    let s = resolve_top(&to_combat(&s));
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        option(&s, P1, 1)
    } else {
        s
    };
    assert!(!s.object(kraken).unwrap().tapped);
    assert!(fish(&s).is_none());

    // Tapped Kraken: the trigger's condition fails.
    let s = position(true, false);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(s.stack.is_empty());
}

/// All-Seeing Arbiter: loots when it enters; whenever you discard, an
/// opponent's creature gets -X/-0, X being the different mana values in your
/// graveyard.
#[test]
fn all_seeing_arbiter_shrinks_a_creature_when_you_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[ALL_SEEING_ARBITER])
        .graveyard(P0, &[ISLAND, LIGHTNING_BOLT])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ALL_SEEING_ARBITER,
        vec![],
        Payment::tap(&islands),
    )));
    // Draw two, then discard a card: the Bear Cub (mana value 2).
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    // Mana values 0, 1 and 2.
    assert_eq!(s.power(angel), Some(1));
    assert_eq!(s.toughness(angel), Some(4));
}

/// Wiretapping: hideaway; whenever you draw your first card in your draw
/// step, draw a card, and with nine or more cards in hand you may play the
/// exiled card free.
#[test]
fn wiretapping_draws_and_plays_the_hidden_card_with_nine_cards() {
    for (extra, played) in [(7, true), (6, false)] {
        let mut hand = vec![WIRETAPPING];
        hand.extend(vec![FOREST; extra]);
        let s = Scenario::new()
            .battlefield(P0, &[ISLAND; 5])
            .hand(P0, &hand)
            .library(P0, &[BEAR_CUB, FOREST, FOREST, FOREST, FOREST])
            .unknown_library(P0, 5)
            .unknown_library(P1, 10)
            .build();
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &WIRETAPPING,
            vec![],
            Payment::tap(&islands),
        )));
        let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
        let s = choose(&s, P0, vec![cub]);
        let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            keep_all(&s)
        } else {
            s
        };
        let hidden = exiled(&s, &BEAR_CUB);
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::Draw && !s.stack.is_empty()
        });
        let hand_size = s.player(P0).hand.len();
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).hand.len(), hand_size + 1, "drew a card");
        assert_eq!(s.player(P0).hand.len(), extra + 2);
        // Played free, or not offered.
        assert_eq!(
            matches!(s.pending, Some(Decision::EffectChoice { .. })),
            played
        );
        if played {
            let s = cast_from(&s, P0, hidden, vec![], free()).unwrap();
            let s = resolve_top(&s);
            assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
        }
    }
}

/// Backstreet Bruiser: a defender until there are two or more counters
/// among P0's creatures (two of one kind on itself do; an opponent's
/// don't).
#[test]
fn backstreet_bruiser_attacks_with_two_counters_among_your_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BACKSTREET_BRUISER])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .build();
    let bruiser = s.find_on_battlefield(P0, &BACKSTREET_BRUISER).unwrap();
    assert!(
        try_attack_enlisting(&s, P0, &[bruiser], &[], P1).is_err(),
        "the opponent's counters don't count"
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BACKSTREET_BRUISER])
        .counters(P0, &BACKSTREET_BRUISER, CounterKind::PlusOnePlusOne, 2)
        .build();
    let bruiser = s.find_on_battlefield(P0, &BACKSTREET_BRUISER).unwrap();
    assert!(try_attack_enlisting(&s, P0, &[bruiser], &[], P1).is_ok());
}
