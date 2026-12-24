//! Behaviour tests for the white cards of Conspiracy (CNS): each test plays the card and
//! checks the result against its Oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The permanents `player` controls with this name, a token's without its
/// "Token" (rule 111.4).
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|&id| {
            let its = s.characteristics(id).unwrap().name.clone();
            its.strip_suffix(" Token").unwrap_or(&its) == name
        })
        .collect()
}

/// Custodi Soulbinders: a counter for each other creature on the
/// battlefield, either player's; each counter removed makes a flying
/// Spirit.
#[test]
fn custodi_soulbinders_counts_other_creatures_and_makes_spirits() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CUSTODI_SOULBINDERS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .build();
    let s = play(&s, P0, &CUSTODI_SOULBINDERS, vec![]);
    let binders = bf(&s, P0, &CUSTODI_SOULBINDERS);
    assert_eq!(plus(&s, binders), 2);
    let make = |s: &GameState| {
        let i = ability_index(s, binders, "Create a 1/1");
        activate(s, P0, binders, i, vec![], Payment::from_pool())
    };
    let s = make(&s).unwrap();
    assert_eq!(plus(&s, binders), 1, "the counter is a cost");
    let s = resolve_top(&s);
    let spirit = all_named(&s, P0, "Spirit")[0];
    assert_eq!(pt(&s, spirit), (1, 1));
    assert!(s.has_keyword(spirit, Keyword::Flying));
}

/// With no counter to remove the ability can't be activated (rule 602.2b).
#[test]
fn custodi_soulbinders_needs_a_counter() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CUSTODI_SOULBINDERS])
        .build();
    let r = use_ability(&s, P0, &CUSTODI_SOULBINDERS, "Create a 1/1", vec![]);
    assert!(r.is_err());
}

/// Rousing of Souls: a Spirit for each nonland card revealed, all for its
/// controller; then each player draws the revealed card.
#[test]
fn rousing_of_souls_counts_nonland_cards_of_each_player() {
    for (mine, theirs, spirits) in [
        (GRIZZLY_BEARS, SHOCK, 2),
        (FOREST, SHOCK, 1),
        (GRIZZLY_BEARS, FOREST, 1),
        (FOREST, FOREST, 0),
    ] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[ROUSING_OF_SOULS])
            .library(P0, &[mine.clone(), HILL_GIANT])
            .library(P1, &[theirs.clone(), HILL_GIANT])
            .build();
        let s = play(&s, P0, &ROUSING_OF_SOULS, vec![]);
        assert_eq!(all_named(&s, P0, "Spirit").len(), spirits);
        assert!(all_named(&s, P1, "Spirit").is_empty());
        assert!(s.find_in_hand(P0, &mine).is_some());
        assert!(s.find_in_hand(P1, &theirs).is_some());
        assert_eq!(s.player(P0).library.len(), 1);
        assert_eq!(s.player(P1).library.len(), 1);
    }
}

/// Resolves P0's `card` up to the first vote, the opponent having a creature
/// or two to vote about.
fn vote_on(scenario: Scenario, card: &OracleId) -> GameState {
    let s = plenty(scenario, P0)
        .hand(P0, std::slice::from_ref(card))
        .build();
    let mut s = play(&s, P0, card, vec![]);
    while s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Brago's Representative: an additional vote (701.38d), cast right after
/// the first.
#[test]
fn bragos_representative_votes_twice() {
    let s = vote_on(
        Scenario::new()
            .battlefield(P0, &[BRAGOS_REPRESENTATIVE])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT]),
        &COUNCILS_JUDGMENT,
    );
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose(&choose(&s, P0, vec![bears]), P0, vec![bears]);
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Council Guardian: protection from each color with the most votes, which
/// lasts; other colors still reach it.
#[test]
fn council_guardian_gains_the_colors_voted_for() {
    let s = vote_on(Scenario::new(), &COUNCIL_GUARDIAN);
    // Blue, black, red, green, as printed.
    let reds = option(&option(&s, P0, 2), P1, 2);
    let split = option(&option(&s, P0, 2), P1, 0);
    let bolt = |s: &GameState| {
        let guardian = bf(s, P0, &COUNCIL_GUARDIAN);
        let ability =
            |color| Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(color));
        let abilities = s.characteristics(guardian).unwrap().abilities.clone();
        [Color::Blue, Color::Black, Color::Red, Color::Green]
            .map(|c| abilities.contains(&ability(c)))
    };
    assert_eq!(bolt(&reds), [false, false, true, false]);
    assert_eq!(bolt(&split), [true, false, true, false], "tied for most");
    let later = advance_until(&reds, |s| s.turn.step == Step::End);
    assert_eq!(bolt(&later), [false, false, true, false]);
}

/// Council's Judgment: each nonland permanent you don't control with the
/// most votes, without targeting it.
#[test]
fn councils_judgment_exiles_what_was_voted_for() {
    let s = vote_on(
        Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST]),
        &COUNCILS_JUDGMENT,
    );
    let vote = |s: &GameState, player, card| {
        let objects = vec![card];
        apply(
            s,
            GameAction::ChooseObjects { player, objects },
            &ApplyFlags::NONE,
        )
    };
    assert!(vote(&s, P0, bf(&s, P0, &SAVANNAH_LIONS)).is_err());
    assert!(vote(&s, P0, bf(&s, P1, &FOREST)).is_err());
    let s = vote(&s, P0, bf(&s, P1, &GRIZZLY_BEARS)).unwrap();
    let s = vote(&s, P1, bf(&s, P1, &HILL_GIANT)).unwrap();
    assert_eq!(exiled_owned_by(&s, P1).len(), 2, "tied");
}

/// Custodi Squire: the artifact, creature or enchantment cards of yours with
/// the most votes, back to your hand.
#[test]
fn custodi_squire_returns_the_cards_voted_for() {
    let s = vote_on(
        Scenario::new()
            .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING, LIGHTNING_BOLT])
            .graveyard(P1, &[HILL_GIANT]),
        &CUSTODI_SQUIRE,
    );
    let Some(Decision::EffectChoice { .. }) = &s.pending else {
        panic!("{:?}", s.pending);
    };
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bolt],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let both = choose(&choose(&s, P0, vec![ring]), P1, vec![bears]);
    assert_eq!(both.player(P0).hand.len(), 2);
    let one = choose(&choose(&s, P0, vec![ring]), P1, vec![ring]);
    assert!(one.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(one.player(P0).hand.len(), 1);
}
