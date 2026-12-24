//! Behaviour tests for the green March of the Machine Commander (MOC)
//! cards, each checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Conclave Sledge-Captain: each backup ability triggers and grants on its
/// own, so a creature targeted twice has the damage trigger twice.
#[test]
fn conclave_sledge_captain_backs_up_three_times() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CONCLAVE_SLEDGE_CAPTAIN])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mut s = play(&s, P0, &CONCLAVE_SLEDGE_CAPTAIN, vec![]);
    let captain = bf(&s, P0, &CONCLAVE_SLEDGE_CAPTAIN);
    for target in [bears, captain, bears] {
        s = choose_targets(&s, P0, vec![Target::Object(target)]);
    }
    let s = resolve_stack(&s);
    assert_eq!((plus(&s, bears), plus(&s, captain)), (2, 1));
    assert!(s.has_keyword(bears, Keyword::Trample));
    // 4 combat damage: two triggers of 4 counters each.
    let s = hit_unblocked(&s, bears);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(plus(&s, bears), 10);
    assert_eq!(s.player(P1).life, 16);
}

/// Emergent Woodwurm: the backed-up creature's own power is X, both for
/// how many cards it looks at and for the mana value.
#[test]
fn emergent_woodwurm_looks_as_deep_as_the_attackers_power() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .hand(P0, &[EMERGENT_WOODWURM])
        .library(
            P0,
            &[
                SERRA_ANGEL,
                LIGHTNING_BOLT,
                FOREST,
                LEONIN_SCIMITAR,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = play(&s, P0, &EMERGENT_WOODWURM, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(elves)]));
    assert_eq!(pt(&s, elves), (4, 4));
    let find = |card: &OracleId| find_in_library(&s, P0, card).unwrap();
    let refused = [
        find(&SERRA_ANGEL),
        find(&LIGHTNING_BOLT),
        find(&GRIZZLY_BEARS),
    ];
    let forest = find(&FOREST);
    let s = resolve_top(&attack(&at_declare_attackers(&s), P0, &[elves], P1));
    for card in refused {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![card],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = choose(&s, P0, vec![forest]);
    bf(&s, P0, &FOREST);
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Sandsteppe War Riders: bolster for the differently named artifact
/// tokens you control.
#[test]
fn sandsteppe_war_riders_bolsters_by_artifact_token_names() {
    use mtg_engine::cards::token_ids::*;
    let token = |id| cards::token(id).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[SANDSTEPPE_WAR_RIDERS, GRIZZLY_BEARS, SOL_RING])
        .permanent(P0, token(&TREASURE))
        .permanent(P0, token(&TREASURE))
        .permanent(P0, token(&BLOOD))
        .permanent(P1, token(&PHYREXIAN_GOLEM))
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    assert_eq!(plus(&s, bears), 2);
}

/// Vivien's Talent: a loyalty counter for each nontoken creature you
/// control that enters, and a +1 that finds a creature or land card.
#[test]
fn viviens_talent_adds_loyalty_and_finds_creatures_and_lands() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LILIANA_VESS])
        .attached(P0, &VIVIENS_TALENT, P0, &LILIANA_VESS)
        .hand(P0, &[GRIZZLY_BEARS, RAISE_THE_ALARM])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                FOREST,
                SERRA_ANGEL,
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let liliana = bf(&s, P0, &LILIANA_VESS);
    let loyalty = |s: &GameState| s.object(liliana).unwrap().counter(&CounterKind::Loyalty);
    let s = resolve_stack(&play(&s, P0, &RAISE_THE_ALARM, vec![]));
    assert_eq!(loyalty(&s), 5);
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(loyalty(&s), 6);
    let i = ability_index(&s, liliana, "Look at the top four");
    let s = resolve_top(&activate(&s, P0, liliana, i, vec![], Payment::default()).unwrap());
    assert_eq!(loyalty(&s), 7);
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let action = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bolt],
    };
    assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Path of the Animist: up to two basic lands, tapped; then the vote, whose
/// outcome does nothing outside a Planechase game (rules 701.31a, 311.7).
#[test]
fn path_of_the_animist_searches_and_votes() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PATH_OF_THE_ANIMIST])
        .library(P0, &[FOREST, HILL_GIANT, MOUNTAIN, ISLAND])
        .build();
    let before = s.permanents_controlled_by(P0).len();
    let s = play(&s, P0, &PATH_OF_THE_ANIMIST, vec![]);
    let in_library = |c: &OracleId| {
        let cards = &s.player(P0).library;
        let found = cards
            .iter()
            .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(c));
        *found.unwrap()
    };
    let cards = [in_library(&FOREST), in_library(&ISLAND)];
    let s = choose(&s, P0, cards.to_vec());
    assert_eq!(s.permanents_controlled_by(P0).len(), before + 2);
    let lands = [FOREST, ISLAND].map(|c| s.find_all_on_battlefield(P0, &c));
    assert!(lands.iter().flatten().any(|l| s.object(*l).unwrap().tapped));
    // You vote first.
    assert_eq!(s.pending.as_ref().unwrap().player(), P0);
    assert_eq!(queries::choice_labels(&s), ["planeswalk", "chaos"]);
    for (yours, theirs) in [(0, 0), (0, 1), (1, 1)] {
        let voted = option(&option(&s, P0, yours), P1, theirs);
        assert!(voted.pending.is_none() && voted.stack.is_empty());
        assert_eq!(voted.battlefield, s.battlefield);
        assert_eq!(voted.command, s.command);
        assert!(voted.find_in_graveyard(P0, &PATH_OF_THE_ANIMIST).is_some());
    }
}
