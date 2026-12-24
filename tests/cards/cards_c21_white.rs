//! Commander 2021 (C21): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Bronze Guardian ---------------------------------------------------------------------

/// Bronze Guardian: double strike, power the number of artifacts you control
/// (itself included), in every zone (rule 604.3).
#[test]
fn bronze_guardian_counts_your_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[BRONZE_GUARDIAN, SOL_RING, BEAR_CUB])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[BRONZE_GUARDIAN])
        .build();
    let guardian = bf(&s, P0, &BRONZE_GUARDIAN);
    assert_eq!(pt(&s, guardian), (2, 5));
    assert!(s.has_keyword(guardian, Keyword::DoubleStrike));
    let in_hand = s.find_in_hand(P0, &BRONZE_GUARDIAN).unwrap();
    assert_eq!(s.power(in_hand), Some(2), "in the hand too");
}

/// It has ward {2}, and so do the other artifacts you control, not your
/// other permanents; unpaid, the spell is countered.
#[test]
fn bronze_guardian_gives_your_other_artifacts_ward() {
    let s = Scenario::new()
        .battlefield(P0, &[BRONZE_GUARDIAN, SOL_RING, BEAR_CUB])
        .active_player(P1)
        .hand(P1, &[NATURALIZE, SHOCK, SHOCK])
        .mana(P1, ManaType::Green, 4)
        .mana(P1, ManaType::Red, 2)
        .build();
    let at = |card: &OracleId, what: &OracleId| {
        let on = Target::Object(bf(&s, P0, what));
        cast(&s, P1, card, vec![on], Payment::from_pool())
    };
    assert_eq!(at(&SHOCK, &BEAR_CUB).stack.len(), 1, "no ward");
    assert_eq!(
        at(&SHOCK, &BRONZE_GUARDIAN).stack.len(),
        2,
        "one ward, not two"
    );
    let ring = at(&NATURALIZE, &SOL_RING);
    assert_eq!(ring.stack.len(), 2);
    let ring = resolve_top(&ring);
    let unpaid = resolve_stack(&pay(&ring, P1, None));
    assert!(unpaid.find_on_battlefield(P0, &SOL_RING).is_some());
    let paid = resolve_stack(&pay(&ring, P1, Some(Payment::from_pool())));
    assert!(paid.find_on_battlefield(P0, &SOL_RING).is_none());
}

/// Once triggered, the ward counters the spell even if the guardian is gone
/// (the ruling).
#[test]
fn bronze_guardian_ward_still_works_once_triggered() {
    let s = Scenario::new()
        .battlefield(P0, &[BRONZE_GUARDIAN, SOL_RING])
        .active_player(P1)
        .hand(P1, &[NATURALIZE])
        .hand(P0, &[SWORDS_TO_PLOWSHARES])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let ring = Target::Object(bf(&s, P0, &SOL_RING));
    let guardian = Target::Object(bf(&s, P0, &BRONZE_GUARDIAN));
    let s = cast(&s, P1, &NATURALIZE, vec![ring], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &SWORDS_TO_PLOWSHARES, vec![guardian]);
    assert!(s.find_on_battlefield(P0, &BRONZE_GUARDIAN).is_none());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        pay(&s, P1, None)
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

// ----- Combat Calligrapher -----------------------------------------------------------------

fn inkling() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-inkling"),
        "Test Inkling",
        "{1}",
        &["Inkling"],
        2,
        2,
    )
}

/// Combat Calligrapher: attacking your opponent makes one tapped 2/1 flying
/// Inkling attacking them, however many creatures attack (508.3e).
#[test]
fn combat_calligrapher_makes_an_attacking_inkling() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COMBAT_CALLIGRAPHER, BEAR_CUB])
        .build();
    let (bird, bear) = (bf(&s, P0, &COMBAT_CALLIGRAPHER), bf(&s, P0, &BEAR_CUB));
    assert!(s.has_keyword(bird, Keyword::Flying));
    let s = attack(&s, P0, &[bird, bear], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let ink = s.find_on_battlefield_named(P0, "Inkling Token").unwrap();
    assert_eq!(pt(&s, ink), (2, 1));
    assert!(s.has_keyword(ink, Keyword::Flying));
    assert!(s.object(ink).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 3 - 2 - 2);
}

/// An opponent's Inklings can't attack you, their other creatures can, and
/// an attack on you makes no Inkling; your own Inklings attack freely.
#[test]
fn combat_calligrapher_stops_inklings_attacking_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COMBAT_CALLIGRAPHER])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, inkling())
        .build();
    let ink = s.find_on_battlefield_named(P1, "Test Inkling").unwrap();
    assert!(try_declare_attack(&s, P1, &[ink], P0).is_err());
    let s = attack(&s, P1, &[bf(&s, P1, &BEAR_CUB)], P0);
    assert!(s.stack.is_empty(), "you aren't your own opponent");
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COMBAT_CALLIGRAPHER])
        .permanent(P0, inkling())
        .build();
    let ink = s.find_on_battlefield_named(P0, "Test Inkling").unwrap();
    assert!(try_declare_attack(&s, P0, &[ink], P1).is_ok());
}

/// Nor planeswalkers you control.
#[test]
fn combat_calligrapher_protects_your_planeswalkers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COMBAT_CALLIGRAPHER])
        .permanent(P0, test_jace())
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, inkling())
        .build();
    let name = test_jace().name.clone();
    let jace = s.find_on_battlefield_named(P0, &name).unwrap();
    let at_jace = |attacker| {
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker,
                    target: AttackTarget::Planeswalker(jace),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(at_jace(s.find_on_battlefield_named(P1, "Test Inkling").unwrap()).is_err());
    assert!(at_jace(bf(&s, P1, &BEAR_CUB)).is_ok());
}

// ----- Digsite Engineer --------------------------------------------------------------------

/// Digsite Engineer: an artifact spell cast, {2} paid, makes a Construct
/// that counts itself, before that spell resolves (the ruling).
#[test]
fn digsite_engineer_builds_a_construct_for_two() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[DIGSITE_ENGINEER])
            .hand(P0, &[SOL_RING, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.stack.len(), 1, "not an artifact");
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let no = resolve_stack(&pay(&s, P0, None));
    assert_eq!(no.find_on_battlefield_named(P0, "Construct Token"), None);
    let yes = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(yes.stack.len(), 1, "Sol Ring is still a spell");
    let construct = yes
        .find_on_battlefield_named(P0, "Construct Token")
        .unwrap();
    assert_eq!(pt(&yes, construct), (1, 1));
    let yes = resolve_top(&yes);
    assert_eq!(pt(&yes, construct), (2, 2));
}

// ----- Guardian Archon ---------------------------------------------------------------------

/// Guardian Archon: once revealed, you and the target have protection from
/// the chosen opponent: their spells can't target either, their creatures
/// can't block it, and their damage to either is prevented. Your own spells
/// still work, and only once ever.
#[test]
fn guardian_archon_protects_from_the_chosen_opponent() {
    let s = plenty(
        plenty(
            Scenario::new()
                .hand(P0, &[GUARDIAN_ARCHON, GIANT_GROWTH])
                .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
                .battlefield(P1, &[GRIZZLY_BEARS])
                .hand(P1, &[SHOCK, PYROCLASM])
                .unknown_library(P0, 5)
                .unknown_library(P1, 5),
            P0,
        ),
        P1,
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &GUARDIAN_ARCHON, vec![]));
    assert!(s.pending.is_none(), "one opponent to choose");
    let (bear, angel) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &SERRA_ANGEL));
    let theirs = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    assert!(use_ability(&s, P0, &GUARDIAN_ARCHON, "Reveal", vec![theirs]).is_err());
    let s = use_ability(
        &s,
        P0,
        &GUARDIAN_ARCHON,
        "Reveal",
        vec![Target::Object(bear)],
    )
    .unwrap();
    let s = resolve_top(&s);
    let again = use_ability(
        &s,
        P0,
        &GUARDIAN_ARCHON,
        "Reveal",
        vec![Target::Object(bear)],
    );
    assert!(again.is_err(), "only once");
    let p1 = act(&s, GameAction::pass(P0));
    let shock = |at: Target| try_cast(&p1, P1, &SHOCK, vec![at], Payment::from_pool());
    assert!(shock(Target::Player(P0)).is_err());
    assert!(shock(Target::Object(bear)).is_err());
    assert!(shock(Target::Object(angel)).is_ok(), "only the target");
    let grown = play(&s, P0, &GIANT_GROWTH, vec![Target::Object(bear)]);
    assert_eq!(pt(&grown, bear), (5, 5));
    // It can't be blocked by their creatures.
    let combat = to_declare_attackers(&s);
    let combat = attack(&combat, P0, &[bear, angel], P1);
    let combat = to_declare_blockers(&combat);
    let blocker = bf(&combat, P1, &GRIZZLY_BEARS);
    assert!(try_declare_blocks(&combat, P1, &[(blocker, bear)]).is_err());
    // Until end of turn.
    let next = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let next = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&next);
    assert!(
        try_cast(
            &next,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Damage from the chosen player's sources that doesn't target is
/// prevented too, to you and to the target.
#[test]
fn guardian_archon_prevents_the_chosen_players_damage() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GUARDIAN_ARCHON, BEAR_CUB, GRIZZLY_BEARS])
            .chosen_player(P0, &GUARDIAN_ARCHON, P1)
            .hand(P1, &[EARTHQUAKE]),
        P1,
    )
    .build();
    let s = act(&s, GameAction::pass(P1));
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = use_ability(
        &s,
        P0,
        &GUARDIAN_ARCHON,
        "Reveal",
        vec![Target::Object(bear)],
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&cast_x(
        &s,
        P1,
        &EARTHQUAKE,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// A player who didn't choose an opponent as it entered can't pay the cost:
/// nobody chose one, or an opponent did and it changed hands (the ruling).
#[test]
fn guardian_archon_needs_the_player_you_chose() {
    // Bear Cub becomes a copy of it on the battlefield.
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GUARDIAN_ARCHON, BEAR_CUB])
            .hand(P0, &[CYTOSHAPE]),
        P0,
    )
    .build();
    let archon = bf(&s, P0, &GUARDIAN_ARCHON);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &CYTOSHAPE, vec![Target::Object(cub)]);
    let s = choose(&s, P0, vec![archon]);
    assert_eq!(pt(&s, cub), (5, 5));
    let reveal = |of: ObjectId| {
        let i = ability_index(&s, of, "Reveal");
        let at = vec![Target::Object(cub)];
        activate(&s, P0, of, i, at, Payment::from_pool())
    };
    assert!(reveal(cub).is_err(), "nobody was chosen for it");
    assert!(reveal(archon).is_ok());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GUARDIAN_ARCHON])
        .chosen_player(P1, &GUARDIAN_ARCHON, P0)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P1, &[HARMLESS_OFFERING])
        .mana(P1, ManaType::Red, 3)
        .build();
    let archon = bf(&s, P1, &GUARDIAN_ARCHON);
    let s = give_away(&s, P1, archon);
    let s = act(&s, GameAction::pass(P1));
    let bear = Target::Object(bf(&s, P0, &BEAR_CUB));
    assert!(use_ability(&s, P0, &GUARDIAN_ARCHON, "Reveal", vec![bear]).is_err());
}

// ----- Scholarship Sponsor -----------------------------------------------------------------

/// Scholarship Sponsor: the player with fewer lands, the opponent here,
/// fetches up to the difference in basics, tapped; the one with the most
/// doesn't search.
#[test]
fn scholarship_sponsor_catches_up_whoever_is_behind() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .battlefield(P1, &[SWAMP])
            .library(P0, &[FOREST])
            .library(P1, &[ISLAND, ISLAND, ISLAND, STOMPING_GROUND])
            .hand(P0, &[SCHOLARSHIP_SPONSOR]),
        P0,
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &SCHOLARSHIP_SPONSOR, vec![]));
    let islands: Vec<ObjectId> = s
        .player(P1)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&ISLAND))
        .collect();
    let pick = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(
        pick(islands.clone()).is_err(),
        "three is over the difference"
    );
    assert!(pick(islands[..1].to_vec()).is_ok(), "fewer is allowed");
    let s = resolve_stack(&pick(islands[..2].to_vec()).unwrap());
    assert!(s.pending.is_none(), "you don't search");
    let found = s.find_all_on_battlefield(P1, &ISLAND);
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|id| s.object(*id).unwrap().tapped));
    assert_eq!(s.player(P0).library.len(), 1);
}

/// With equal numbers of lands nobody searches; behind, you do.
#[test]
fn scholarship_sponsor_on_even_or_behind() {
    let game = |theirs: &[OracleId]| {
        let s = plenty(
            Scenario::new()
                .battlefield(P0, &[FOREST])
                .battlefield(P1, theirs)
                .library(P0, &[FOREST, FOREST])
                .library(P1, &[ISLAND])
                .hand(P0, &[SCHOLARSHIP_SPONSOR]),
            P0,
        )
        .build();
        resolve_stack(&play(&s, P0, &SCHOLARSHIP_SPONSOR, vec![]))
    };
    assert!(game(&[SWAMP]).pending.is_none());
    let s = game(&[SWAMP, SWAMP]);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_stack(&choose(&s, P0, vec![forest]));
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 2);
}
