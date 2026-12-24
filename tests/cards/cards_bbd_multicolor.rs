//! Behaviour tests for the multicolor Battlebond (BBD) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn hand(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

/// Archon of Valor's Reach: nobody casts spells of the chosen type, chosen
/// among the five (not creature) as it enters.
#[test]
fn archon_of_valors_reach_stops_the_chosen_type() {
    let s = plenty(
        Scenario::new().hand(P0, &[ARCHON_OF_VALORS_REACH, DIVINATION, LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let s = play(&s, P0, &ARCHON_OF_VALORS_REACH, vec![]);
    let creature = GameAction::ChooseName {
        player: P0,
        name: "Creature".into(),
    };
    assert!(apply(&s, creature, &ApplyFlags::NONE).is_err());
    let s = name(&s, P0, "Sorcery");
    let mut s = plenty(Scenario::new(), P0).add_to(&s);
    s.priority = Some(P0);
    assert!(try_cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()).is_err());
    let p1 = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, p1, Payment::from_pool()).is_ok());
}

/// Azra Oddsmaker: discard a card, choose a creature, and draw two for each
/// time it deals combat damage to a player this turn.
#[test]
fn azra_oddsmaker_bets_a_card_on_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AZRA_ODDSMAKER, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 9)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let no = choose(&s, P0, vec![]);
    assert!(no.pending.is_none() && hand(&no, P0) == 1);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let (bears, it) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &AZRA_ODDSMAKER));
    let s = choose(&s, P0, vec![bears]);
    let hit = |a| hand(&resolve_stack(&hit_unblocked(&s, a)), P0);
    assert_eq!((hit(bears), hit(it)), (2, 0));
}

/// Last One Standing: one creature, chosen at random, survives.
#[test]
fn last_one_standing_spares_one_creature() {
    let mut spared = std::collections::BTreeSet::new();
    for seed in 0..20 {
        let s = pool_for(
            Scenario::new()
                .seed(seed)
                .hand(P0, &[LAST_ONE_STANDING])
                .battlefield(P0, &[GRIZZLY_BEARS])
                .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL]),
            P0,
            "{1}{B}{R}",
        )
        .build();
        let s = play(&s, P0, &LAST_ONE_STANDING, vec![]);
        let left: Vec<_> = s.permanents().map(|o| o.card.name.clone()).collect();
        assert_eq!(left.len(), 1);
        spared.insert(left[0].clone());
    }
    assert_eq!(spared.len(), 3);
}

/// Rushblade Commander: Warriors you control have haste.
#[test]
fn rushblade_commander_hastens_your_warriors() {
    let s = Scenario::new()
        .battlefield(P0, &[RUSHBLADE_COMMANDER, SICKLE_DANCER, GRIZZLY_BEARS])
        .battlefield(P1, &[SICKLE_DANCER])
        .build();
    let haste = |p, c: &OracleId| s.has_keyword(bf(&s, p, c), Keyword::Haste);
    assert!(haste(P0, &SICKLE_DANCER) && haste(P0, &RUSHBLADE_COMMANDER));
    assert!(!haste(P0, &GRIZZLY_BEARS) && !haste(P1, &SICKLE_DANCER));
}

/// Vampire Charmseeker: an instant, sorcery or creature card from any
/// graveyard, to its owner's hand.
#[test]
fn vampire_charmseeker_returns_a_card_to_its_owner() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VAMPIRE_CHARMSEEKER])
        .graveyard(P1, &[LIGHTNING_BOLT, SOL_RING])
        .build();
    let bolt = Target::Object(s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap());
    let ring = Target::Object(s.find_in_graveyard(P1, &SOL_RING).unwrap());
    let s = play(&s, P0, &VAMPIRE_CHARMSEEKER, vec![]);
    let artifact = GameAction::ChooseTargets {
        player: P0,
        targets: vec![ring],
    };
    assert!(apply(&s, artifact, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![bolt]));
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
}
