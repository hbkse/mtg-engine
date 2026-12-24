//! Behaviour tests for the blue Shadowmoor (SHM) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn top_of_library(s: &GameState, p: PlayerId) -> Option<OracleId> {
    let id = *s.player(p).library.first()?;
    s.object(id).unwrap().card.oracle_id.clone()
}

/// Answers the "put the rest on the bottom in any order" decision.
fn order_rest(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, P0, cards.clone()),
        other => panic!("expected an order decision, got {other:?}"),
    }
}

/// Advice from the Fae: more creatures than each other player: two of the
/// top five go to your hand, the rest on the bottom.
#[test]
fn advice_from_the_fae_takes_two_when_ahead_on_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ADVICE_FROM_THE_FAE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(
            P0,
            &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS, SOL_RING, SOL_RING],
        )
        .mana(P0, ManaType::Blue, 3)
        .build();
    let top: Vec<ObjectId> = s.player(P0).library.iter().take(5).copied().collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADVICE_FROM_THE_FAE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![top[0], top[1]]);
    let s = order_rest(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_none());
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(
        top_of_library(&s, P0),
        Some(SOL_RING.clone()),
        "rest on the bottom"
    );
}

/// Advice from the Fae: otherwise (tied or behind), one card.
#[test]
fn advice_from_the_fae_takes_one_when_not_ahead() {
    for p1_creatures in [vec![GRIZZLY_BEARS], vec![GRIZZLY_BEARS, HILL_GIANT]] {
        let s = Scenario::new()
            .hand(P0, &[ADVICE_FROM_THE_FAE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &p1_creatures)
            .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS, SOL_RING])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let top: Vec<ObjectId> = s.player(P0).library.iter().take(5).copied().collect();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ADVICE_FROM_THE_FAE,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose(&s, P0, vec![top[2]]);
        let s = order_rest(&s);
        assert!(s.find_in_hand(P0, &SWAMP).is_some());
        assert!(s.find_in_hand(P0, &FOREST).is_none());
        assert_eq!(s.player(P0).library.len(), 5);
    }
}

/// Biting Tether: "You control enchanted creature. At the beginning of your
/// upkeep, put a -1/-1 counter on enchanted creature."
#[test]
fn biting_tether_steals_and_shrinks_on_your_upkeep_only() {
    let s = Scenario::new()
        .hand(P0, &[BITING_TETHER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BITING_TETHER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().controller, P0);
    // The opponent's upkeep (turn 2) puts nothing; mine (turn 3) puts one.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert_eq!(s.power(bears), Some(1));
}

/// Briarberry Cohort: "Flying. +1/+1 as long as you control another blue
/// creature."
#[test]
fn briarberry_cohort_grows_with_another_blue_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIARBERRY_COHORT])
        .build();
    let cohort = s.find_on_battlefield(P0, &BRIARBERRY_COHORT).unwrap();
    assert!(s.has_keyword(cohort, Keyword::Flying));
    assert_eq!(s.power(cohort), Some(1));

    let s = Scenario::new()
        .battlefield(P0, &[BRIARBERRY_COHORT, AIR_ELEMENTAL])
        .build();
    let cohort = s.find_on_battlefield(P0, &BRIARBERRY_COHORT).unwrap();
    assert_eq!((s.power(cohort), s.toughness(cohort)), (Some(2), Some(2)));

    let s = Scenario::new()
        .battlefield(P0, &[BRIARBERRY_COHORT, GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let cohort = s.find_on_battlefield(P0, &BRIARBERRY_COHORT).unwrap();
    assert_eq!(
        s.power(cohort),
        Some(1),
        "only your own blue creatures count"
    );
}

/// Cerulean Wisps: "Target creature becomes blue until end of turn. Untap
/// that creature. Draw a card."
#[test]
fn cerulean_wisps_makes_blue_untaps_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[CERULEAN_WISPS])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CERULEAN_WISPS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.characteristics(bears).unwrap().colors, vec![Color::Blue]);
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), hand_before, "cast one, drew one");
}

/// Consign to Dream: "Return target permanent to its owner's hand. If that
/// permanent is red or green, put it on top of its owner's library instead."
#[test]
fn consign_to_dream_bounces_or_tops_by_color() {
    for (card, to_library) in [
        (GRIZZLY_BEARS, true),
        (HILL_GIANT, true),
        (ELITE_VANGUARD, false),
        (SOL_RING, false),
    ] {
        let s = Scenario::new()
            .hand(P0, &[CONSIGN_TO_DREAM])
            .battlefield(P1, std::slice::from_ref(&card))
            .unknown_library(P1, 3)
            .mana(P0, ManaType::Blue, 3)
            .build();
        let target = s.find_on_battlefield(P1, &card).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CONSIGN_TO_DREAM,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        if to_library {
            assert_eq!(top_of_library(&s, P1), Some(card.clone()));
            assert!(s.find_in_hand(P1, &card).is_none());
        } else {
            assert!(s.find_in_hand(P1, &card).is_some());
        }
    }
}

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

fn count_in_exile(s: &GameState, card: &OracleId) -> usize {
    s.exile
        .iter()
        .filter(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(card))
        .count()
}

fn count_in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> usize {
    s.player(p)
        .graveyard
        .iter()
        .filter(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(card))
        .count()
}

/// P1 (active) casts `spell` at P0 / with `targets` and passes priority so
/// that P0 can respond; returns the state with the spell on the stack.
fn p1_casts(s: &GameState, spell: &OracleId, targets: Vec<Target>) -> GameState {
    let s = cast(s, P1, spell, targets, Payment::from_pool());
    act(&s, GameAction::pass(P1))
}

/// Counterbore: counter target spell, then exile every card with its name
/// from its controller's graveyard (all, 701.23b), hand and library (any).
#[test]
fn counterbore_counters_and_exiles_same_name_cards() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, OPT])
        .library(P1, &[ISLAND, LIGHTNING_BOLT, ISLAND])
        .graveyard(P1, &[LIGHTNING_BOLT, OPT])
        .hand(P0, &[COUNTERBORE])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &COUNTERBORE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    // The graveyard's copies (and the countered spell) are exiled without
    // asking; the hand and library are searched by choice.
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2, "one in hand, one in library");
    let s = choose(&s, P0, candidates);
    assert_eq!(s.player(P0).life, 20, "countered");
    assert_eq!(count_in_exile(&s, &LIGHTNING_BOLT), 4);
    assert_eq!(count_in_graveyard(&s, P1, &LIGHTNING_BOLT), 0);
    assert!(s.find_in_graveyard(P1, &OPT).is_some(), "other names stay");
    assert!(s.find_in_hand(P1, &OPT).is_some());
}

/// Counterbore: finding cards in the hand and library is optional.
#[test]
fn counterbore_may_decline_hand_and_library() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[COUNTERBORE])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &COUNTERBORE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert_eq!(count_in_exile(&s, &LIGHTNING_BOLT), 2);
    assert_eq!(count_in_graveyard(&s, P1, &LIGHTNING_BOLT), 0);
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
}

/// Counterbore: cards on the battlefield with the spell's name are untouched.
#[test]
fn counterbore_ignores_the_battlefield() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[COUNTERBORE])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = p1_casts(&s, &GRIZZLY_BEARS, vec![]);
    let bear = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &COUNTERBORE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(count_in_exile(&s, &GRIZZLY_BEARS), 1);
}

/// Counterbore, ruling: a spell that can't be countered stays on the stack,
/// but the search still happens.
#[test]
fn counterbore_on_an_uncounterable_spell_still_searches() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[CARNAGE_TYRANT])
        .graveyard(P1, &[CARNAGE_TYRANT])
        .hand(P0, &[COUNTERBORE])
        .mana(P1, ManaType::Green, 6)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = p1_casts(&s, &CARNAGE_TYRANT, vec![]);
    let tyrant = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &COUNTERBORE,
        vec![Target::Object(tyrant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(count_in_graveyard(&s, P1, &CARNAGE_TYRANT), 0);
    assert_eq!(count_in_exile(&s, &CARNAGE_TYRANT), 1, "the graveyard copy");
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &CARNAGE_TYRANT).is_some(),
        "the uncountered spell resolves"
    );
}

/// Cursecatcher: counter target instant or sorcery spell unless its
/// controller pays {1}.
#[test]
fn cursecatcher_counters_unless_paid() {
    for paid in [false, true] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[CURSECATCHER])
            .battlefield(P1, &[FOREST])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .build();
        let s = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
        let bolt = spell_at(&s, 0);
        let c = bf(&s, P0, &CURSECATCHER);
        let i = ability_index(&s, c, "Counter target");
        let s = activate(&s, P0, c, i, vec![Target::Object(bolt)], Payment::default()).unwrap();
        assert!(
            s.find_in_graveyard(P0, &CURSECATCHER).is_some(),
            "sacrificed"
        );
        let s = resolve_top(&s);
        let forest = bf(&s, P1, &FOREST);
        let s = pay(&s, P1, paid.then(|| Payment::tap(&[forest])));
        let s = settle(&s);
        assert_eq!(s.player(P0).life, if paid { 17 } else { 20 });
    }
}

/// Cursecatcher: a creature spell isn't a legal target.
#[test]
fn cursecatcher_refuses_a_creature_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CURSECATCHER])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = p1_casts(&s, &GRIZZLY_BEARS, vec![]);
    let bear = spell_at(&s, 0);
    let c = bf(&s, P0, &CURSECATCHER);
    let i = ability_index(&s, c, "Counter target");
    assert!(activate(&s, P0, c, i, vec![Target::Object(bear)], Payment::default()).is_err());
}

/// Answers a pending trigger-target choice, when there is one.
fn target_trigger(s: &GameState, p: PlayerId, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, vec![target])
    } else {
        s.clone()
    }
}

/// Deepchannel Mentor: blue creatures you control (itself included) can't
/// be blocked; other creatures can.
#[test]
fn deepchannel_mentor_makes_blue_creatures_unblockable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEEPCHANNEL_MENTOR, CURSECATCHER, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .build();
    let mentor = bf(&s, P0, &DEEPCHANNEL_MENTOR);
    let blue = bf(&s, P0, &CURSECATCHER);
    let green = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[mentor, blue, green], P1);
    let s = to_declare_blockers(&s);
    let cubs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    assert!(try_declare_blocks(&s, P1, &[(cubs[0], mentor)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(cubs[0], blue)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(cubs[0], green)]).is_ok());
}

/// Deepchannel Mentor: only "you control" -- an opponent's blue creature
/// can still be blocked.
#[test]
fn deepchannel_mentor_leaves_opposing_blue_creatures_blockable() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEEPCHANNEL_MENTOR, BEAR_CUB])
        .battlefield(P1, &[CURSECATCHER])
        .build();
    let attacker = bf(&s, P1, &CURSECATCHER);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P1, &[attacker], P0);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P0, &[(cub, attacker)]).is_ok());
}

/// Drowner Initiate: whenever a player casts a blue spell, you may pay {1};
/// if you do, target player mills two cards.
#[test]
fn drowner_initiate_mills_when_paid() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DROWNER_INITIATE, ISLAND])
        .hand(P1, &[CURSECATCHER])
        .mana(P1, ManaType::Blue, 1)
        .unknown_library(P1, 10)
        .unknown_library(P0, 10)
        .build();
    let s = cast(&s, P1, &CURSECATCHER, vec![], Payment::from_pool());
    let s = target_trigger(&s, P0, Target::Player(P1));
    let s = resolve_top(&s);
    let island = bf(&s, P0, &ISLAND);
    let s = pay(&s, P0, Some(Payment::tap(&[island])));
    assert_eq!(s.player(P1).library.len(), 8);
    assert_eq!(s.player(P0).library.len(), 10);
}

/// Drowner Initiate: the payment is optional, and the controller's own blue
/// spells count too; a spell that isn't blue doesn't trigger it.
#[test]
fn drowner_initiate_can_decline_and_needs_a_blue_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[DROWNER_INITIATE, ISLAND])
        .hand(P0, &[CURSECATCHER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P1, 10)
        .unknown_library(P0, 10)
        .build();
    let green = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(green.stack.len(), 1, "no trigger for a green spell");
    let s = cast(&s, P0, &CURSECATCHER, vec![], Payment::from_pool());
    let s = target_trigger(&s, P0, Target::Player(P1));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert_eq!(s.player(P1).library.len(), 10);
}

/// Faerie Swarm: flying; power and toughness equal the number of blue
/// permanents you control (itself included).
#[test]
fn faerie_swarm_counts_your_blue_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[FAERIE_SWARM, CURSECATCHER, GRIZZLY_BEARS])
        .battlefield(P1, &[CURSECATCHER])
        .build();
    let swarm = bf(&s, P0, &FAERIE_SWARM);
    assert!(s.has_keyword(swarm, Keyword::Flying));
    assert_eq!((s.power(swarm), s.toughness(swarm)), (Some(2), Some(2)));
    let s = Scenario::new().battlefield(P0, &[FAERIE_SWARM]).build();
    let swarm = bf(&s, P0, &FAERIE_SWARM);
    assert_eq!((s.power(swarm), s.toughness(swarm)), (Some(1), Some(1)));
}

/// Flow of Ideas: draw a card for each Island you control.
#[test]
fn flow_of_ideas_draws_for_each_island() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, FOREST])
        .battlefield(P1, &[ISLAND])
        .hand(P0, &[FLOW_OF_IDEAS])
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 10)
        .build();
    let s = resolve_top(&cast(&s, P0, &FLOW_OF_IDEAS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Ghastly Discovery: draw two cards, then discard a card.
#[test]
fn ghastly_discovery_draws_two_and_discards_one() {
    let s = Scenario::new()
        .hand(P0, &[GHASTLY_DISCOVERY])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHASTLY_DISCOVERY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2, "spell and discard");
}

/// Ghastly Discovery: conspire (tap two untapped creatures that share a
/// color) copies it.
#[test]
fn ghastly_discovery_conspire_copies_it() {
    let s = Scenario::new()
        .battlefield(P0, &[CURSECATCHER, CURSECATCHER])
        .hand(P0, &[GHASTLY_DISCOVERY])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 10)
        .build();
    let two = s.find_all_on_battlefield(P0, &CURSECATCHER);
    let s = cast(
        &s,
        P0,
        &GHASTLY_DISCOVERY,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Conspire(two.clone())],
            ..Payment::from_pool()
        },
    );
    assert_eq!(s.stack.len(), 2, "the spell and the conspire trigger");
    assert!(two.iter().all(|id| s.object(*id).unwrap().tapped));
    let s = resolve_top(&s);
    // The copy resolves first: draw two, discard one.
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        s
    } else {
        resolve_top(&s)
    };
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    let s = resolve_top(&s);
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 2, "two draws of two, two discards");
}

/// Isleback Spawn: shroud; +4/+8 as long as a library has twenty or fewer
/// cards, once however many libraries are that small.
#[test]
fn isleback_spawn_grows_when_a_library_is_small() {
    let stats = |mine: usize, theirs: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[ISLEBACK_SPAWN])
            .unknown_library(P0, mine)
            .unknown_library(P1, theirs)
            .build();
        let kraken = bf(&s, P0, &ISLEBACK_SPAWN);
        (s.power(kraken), s.toughness(kraken))
    };
    assert_eq!(stats(21, 21), (Some(4), Some(8)));
    assert_eq!(stats(20, 21), (Some(8), Some(16)), "own library");
    assert_eq!(stats(21, 20), (Some(8), Some(16)), "an opponent's library");
    assert_eq!(stats(5, 0), (Some(8), Some(16)), "both small: once");
}

/// Isleback Spawn: shroud.
#[test]
fn isleback_spawn_has_shroud() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ISLEBACK_SPAWN])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let kraken = bf(&s, P0, &ISLEBACK_SPAWN);
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(kraken)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Kinscaer Harpoonist: when it attacks, you may have target creature lose
/// flying until end of turn.
#[test]
fn kinscaer_harpoonist_removes_flying_when_accepted() {
    for accept in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KINSCAER_HARPOONIST])
            .battlefield(P1, &[SERRA_ANGEL])
            .build();
        let h = bf(&s, P0, &KINSCAER_HARPOONIST);
        let angel = bf(&s, P1, &SERRA_ANGEL);
        assert!(s.has_keyword(h, Keyword::Flying));
        let s = attack(&s, P0, &[h], P1);
        let s = target_trigger(&s, P0, Target::Object(angel));
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(accept));
        assert_eq!(s.has_keyword(angel, Keyword::Flying), !accept);
    }
}

/// Kinscaer Harpoonist, ruling: the target may be a creature without flying.
#[test]
fn kinscaer_harpoonist_may_target_a_creature_without_flying() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KINSCAER_HARPOONIST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let h = bf(&s, P0, &KINSCAER_HARPOONIST);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[h], P1);
    let s = target_trigger(&s, P0, Target::Object(cub));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(!s.has_keyword(cub, Keyword::Flying));
}

/// Knacksaw Clique: {1}{U}, {Q}: target opponent exiles the top card of
/// their library; until end of turn you may play it.
#[test]
fn knacksaw_clique_exiles_and_lets_you_play_the_card() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[KNACKSAW_CLIQUE])
        .library(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let k = bf(&s, P0, &KNACKSAW_CLIQUE);
    assert!(s.has_keyword(k, Keyword::Flying));
    let i = ability_index(&s, k, "exiles the top card");
    let s = activate(&s, P0, k, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert!(!s.object(k).unwrap().tapped, "{{Q}} untapped it as a cost");
    let s = settle(&s);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Knacksaw Clique, ruling: {Q} needs a tapped creature.
#[test]
fn knacksaw_clique_needs_to_be_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[KNACKSAW_CLIQUE])
        .library(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let k = bf(&s, P0, &KNACKSAW_CLIQUE);
    let i = ability_index(&s, k, "exiles the top card");
    assert!(activate(&s, P0, k, i, vec![Target::Player(P1)], Payment::from_pool()).is_err());
}

/// Knacksaw Clique: the exiled card can't be played after the turn ends.
#[test]
fn knacksaw_clique_play_permission_lasts_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[KNACKSAW_CLIQUE])
        .library(P1, &[FOREST, ISLAND])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let k = bf(&s, P0, &KNACKSAW_CLIQUE);
    let i = ability_index(&s, k, "exiles the top card");
    let s = activate(&s, P0, k, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    let forest = exiled(&s, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Merrow Wavebreakers: {1}{U}, {Q}: gains flying until end of turn.
#[test]
fn merrow_wavebreakers_gains_flying() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[MERROW_WAVEBREAKERS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let m = bf(&s, P0, &MERROW_WAVEBREAKERS);
    assert!(!s.has_keyword(m, Keyword::Flying));
    let i = ability_index(&s, m, "gains flying");
    let s = settle(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(m, Keyword::Flying));
    assert!(!s.object(m).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.has_keyword(m, Keyword::Flying), "until end of turn");
}

/// Merrow Wavebreakers, ruling: an untapped creature can't pay {Q}.
#[test]
fn merrow_wavebreakers_needs_to_be_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[MERROW_WAVEBREAKERS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let m = bf(&s, P0, &MERROW_WAVEBREAKERS);
    let i = ability_index(&s, m, "gains flying");
    assert!(activate(&s, P0, m, i, vec![], Payment::from_pool()).is_err());
}

/// Parapet Watchers: {W/U}: +0/+1 until end of turn, payable with either.
#[test]
fn parapet_watchers_pumps_toughness_with_white_or_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[PARAPET_WATCHERS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let w = bf(&s, P0, &PARAPET_WATCHERS);
    let i = ability_index(&s, w, "+0/+1");
    let s = settle(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(w), s.toughness(w)), (Some(2), Some(3)));
    let s = settle(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(w), s.toughness(w)), (Some(2), Some(4)));
}

/// Prismwake Merrow: flash; when it enters, target permanent becomes the
/// color or colors of your choice until end of turn.
#[test]
fn prismwake_merrow_recolors_a_permanent_with_several_colors() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PRISMWAKE_MERROW])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRISMWAKE_MERROW,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, P0, Target::Object(bear));
    let s = resolve_top(&s);
    // Blue and black, as a bitmask over white, blue, black, red, green.
    let s = option(&s, P0, 2 | 4);
    let colors = s.characteristics(bear).unwrap().colors;
    assert!(colors.contains(&Color::Blue) && colors.contains(&Color::Black));
    assert!(!colors.contains(&Color::Green), "old colors are replaced");
    let s = Scenario::new().unknown_library(P1, 5).add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(
        s.characteristics(bear)
            .unwrap()
            .colors
            .contains(&Color::Green)
    );
}

/// Prismwake Merrow: it can target any permanent, including a colorless one.
#[test]
fn prismwake_merrow_can_color_an_artifact_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[PRISMWAKE_MERROW])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRISMWAKE_MERROW,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, P0, Target::Object(forest));
    let s = resolve_top(&s);
    let s = option(&s, P0, 8);
    assert_eq!(s.characteristics(forest).unwrap().colors, vec![Color::Red]);
}

/// Puca's Mischief: at your upkeep, you may exchange control of a nonland
/// permanent you control and a nonland permanent an opponent controls with
/// Puca's Mischief: the opponent's permanent can't have a greater mana
/// Put Away: counter target spell; you may shuffle up to one target card
/// from your graveyard into your library.
#[test]
fn put_away_counters_and_shuffles_a_card_in() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[PUT_AWAY])
        .graveyard(P0, &[OPT])
        .unknown_library(P0, 5)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let bolt = spell_at(&s, 0);
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let s = cast(
        &s,
        P0,
        &PUT_AWAY,
        vec![Target::Object(bolt), Target::Object(opt)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &OPT).is_none());
    assert_eq!(s.player(P0).library.len(), 6);
}

/// Put Away: the shuffle is optional, and the card target is up to one.
#[test]
fn put_away_may_skip_the_shuffle() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P0, &[PUT_AWAY, PUT_AWAY])
        .graveyard(P0, &[OPT])
        .unknown_library(P0, 5)
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 8)
        .build();
    // Declining with a target chosen.
    let s = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let bolt = spell_at(&s, 0);
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PUT_AWAY,
        vec![Target::Object(bolt), Target::Object(opt)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert_eq!(s.player(P0).library.len(), 5);
}

/// Put Away: with no graveyard card chosen (up to one), it just counters.
#[test]
fn put_away_with_no_graveyard_target_just_counters() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[PUT_AWAY])
        .graveyard(P0, &[OPT])
        .unknown_library(P0, 5)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PUT_AWAY,
        vec![Target::Object(bolt), Target::Unchosen],
        Payment::from_pool(),
    ));
    // The "you may" is asked even with nothing to shuffle; saying yes
    // does nothing.
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert_eq!(s.player(P0).library.len(), 5);
}

/// Put Away, ruling: a spell that can't be countered stays on the stack,
/// but the graveyard card is still shuffled in.
#[test]
fn put_away_on_an_uncounterable_spell_still_shuffles() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[CARNAGE_TYRANT])
        .hand(P0, &[PUT_AWAY])
        .graveyard(P0, &[OPT])
        .unknown_library(P0, 5)
        .mana(P1, ManaType::Green, 6)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = p1_casts(&s, &CARNAGE_TYRANT, vec![]);
    let tyrant = spell_at(&s, 0);
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PUT_AWAY,
        vec![Target::Object(tyrant), Target::Object(opt)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).library.len(), 6);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &CARNAGE_TYRANT).is_some());
}

/// River Kelpie: when it persists back from the graveyard it draws a card
/// (its own enters-from-a-graveyard trigger).
#[test]
fn river_kelpie_draws_when_it_returns_by_persist() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RIVER_KELPIE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let k = bf(&s, P0, &RIVER_KELPIE);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(k)],
        Payment::from_pool(),
    );
    let s = settle(&act(&s, GameAction::pass(P1)));
    let s = settle(&s);
    let k = bf(&s, P0, &RIVER_KELPIE);
    assert_eq!((s.power(k), s.toughness(k)), (Some(2), Some(2)));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// River Kelpie: another permanent entering from a graveyard draws a card
/// too; entering from anywhere else doesn't.
#[test]
fn river_kelpie_draws_for_another_permanent_from_a_graveyard() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RIVER_KELPIE, KITCHEN_FINKS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let finks = bf(&s, P0, &KITCHEN_FINKS);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(finks)],
        Payment::from_pool(),
    );
    let s = settle(&act(&s, GameAction::pass(P1)));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &KITCHEN_FINKS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "Kitchen Finks came back");
    assert_eq!(s.player(P0).life, 22);
}

/// River Kelpie: a permanent put onto the battlefield from the hand doesn't
/// trigger it.
#[test]
fn river_kelpie_ignores_permanents_that_resolve_from_the_stack() {
    let s = Scenario::new()
        .battlefield(P0, &[RIVER_KELPIE])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 5)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// River Kelpie: whenever a player casts a spell from a graveyard, draw a
/// card (either player's spell).
#[test]
fn river_kelpie_draws_when_a_player_casts_from_a_graveyard() {
    for caster in [P0, P1] {
        let s = Scenario::new()
            .active_player(caster)
            .battlefield(P0, &[RIVER_KELPIE])
            .graveyard(caster, &[DREAM_TWIST])
            .mana(caster, ManaType::Blue, 3)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let card = s.find_in_graveyard(caster, &DREAM_TWIST).unwrap();
        let s = cast_from(
            &s,
            caster,
            card,
            vec![Target::Player(P1)],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            },
        )
        .unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).hand.len(), 1, "caster {caster:?}");
    }
}

/// River Kelpie: a spell cast from the hand doesn't draw.
#[test]
fn river_kelpie_ignores_spells_cast_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[RIVER_KELPIE])
        .hand(P0, &[DREAM_TWIST])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &DREAM_TWIST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Sinking Feeling: the enchanted creature doesn't untap, but has "{1}, put
/// a -1/-1 counter on this creature: untap this creature", which only its
/// controller can activate.
#[test]
fn sinking_feeling_keeps_a_creature_tapped_and_grants_an_untap() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .attached(P0, &SINKING_FEELING, P1, &GRIZZLY_BEARS)
        .battlefield_tapped(P1, &[BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P1, ManaType::Green, 1)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    // P1's untap step.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(bear).unwrap().tapped, "enchanted: doesn't untap");
    assert!(!s.object(cub).unwrap().tapped);
    let s = Scenario::new().mana(P1, ManaType::Green, 1).add_to(&s);
    let i = ability_index(&s, bear, "Untap this creature");
    // Sinking Feeling's controller can't use it.
    assert!(activate(&s, P0, bear, i, vec![], Payment::from_pool()).is_err());
    let s = activate(&s, P1, bear, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.power(bear), Some(1), "the counter is a cost");
    let s = settle(&s);
    assert!(!s.object(bear).unwrap().tapped);
}

/// Spell Syphon: counter target spell unless its controller pays {1} for
/// each blue permanent you control.
#[test]
fn spell_syphon_taxes_by_blue_permanents() {
    for blue in [1usize, 2] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &vec![CURSECATCHER; blue])
            .battlefield(P0, &[ISLAND])
            .hand(P1, &[LIGHTNING_BOLT])
            .hand(P0, &[SPELL_SYPHON])
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, 1)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let s = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
        let bolt = spell_at(&s, 0);
        let s = resolve_top(&cast(
            &s,
            P0,
            &SPELL_SYPHON,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        ));
        // With one blue permanent {1} is enough; with two it isn't.
        // P1 has one spare mana: {1} is payable, {2} isn't.
        let paid = apply(
            &s,
            GameAction::PayCost {
                player: P1,
                payment: Some(Payment::from_pool()),
            },
            &ApplyFlags::NONE,
        );
        if blue == 1 {
            let s = settle(&paid.unwrap());
            assert_eq!(s.player(P0).life, 17);
        } else {
            assert!(paid.is_err(), "{{2}} can't be paid with one mana");
            let s = pay(&s, P1, None);
            assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
        }
    }
}

/// Spell Syphon: declining to pay counters the spell.
#[test]
fn spell_syphon_counters_when_unpaid() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CURSECATCHER])
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[SPELL_SYPHON])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = p1_casts(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPELL_SYPHON,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let s = pay(&s, P1, None);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Thought Reflection: if you would draw a card, draw two instead; they
/// stack, and opponents' draws are untouched.
#[test]
fn thought_reflection_doubles_your_draws() {
    for (reflections, drawn) in [(0usize, 1usize), (1, 2), (2, 4)] {
        let s = Scenario::new()
            .battlefield(P0, &[ISLAND])
            .battlefield(P0, &vec![THOUGHT_REFLECTION; reflections])
            .hand(P0, &[FLOW_OF_IDEAS])
            .mana(P0, ManaType::Blue, 6)
            .unknown_library(P0, 20)
            .build();
        let s = settle(&cast(&s, P0, &FLOW_OF_IDEAS, vec![], Payment::from_pool()));
        assert_eq!(s.player(P0).hand.len(), drawn, "{reflections} reflections");
    }
}

/// Thought Reflection: "if you would draw" -- an opponent's draw isn't doubled.
#[test]
fn thought_reflection_ignores_opponents_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[THOUGHT_REFLECTION])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[FLOW_OF_IDEAS])
        .mana(P1, ManaType::Blue, 6)
        .unknown_library(P1, 20)
        .active_player(P1)
        .build();
    let s = settle(&cast(&s, P1, &FLOW_OF_IDEAS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Whimwader: can't attack unless defending player controls a blue permanent.
#[test]
fn whimwader_attacks_only_into_a_blue_permanent() {
    let setup = |opposing: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[WHIMWADER])
            .battlefield(P1, opposing)
            .build()
    };
    let s = setup(&[GRIZZLY_BEARS]);
    let w = bf(&s, P0, &WHIMWADER);
    assert!(try_declare_attack(&s, P0, &[w], P1).is_err());
    let s = setup(&[CURSECATCHER]);
    let w = bf(&s, P0, &WHIMWADER);
    assert!(try_declare_attack(&s, P0, &[w], P1).is_ok());
    // Any blue permanent, not just a creature: a blue Aura works too.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WHIMWADER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &SINKING_FEELING, P1, &GRIZZLY_BEARS)
        .build();
    let w = bf(&s, P0, &WHIMWADER);
    assert!(try_declare_attack(&s, P0, &[w], P1).is_ok());
}

/// Savor the Moment: "Take an extra turn after this one. Skip the untap
/// step of that turn."
#[test]
fn savor_the_moment_extra_turn_without_untapping() {
    let s = Scenario::new()
        .turn(3)
        .hand(P0, &[SAVOR_THE_MOMENT])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAVOR_THE_MOMENT,
        vec![],
        Payment::tap(&islands),
    ));
    let s = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P0, "the extra turn");
    assert!(islands.iter().all(|i| s.object(*i).unwrap().tapped));
    let s = advance_until(&s, |s| s.turn.number == 5 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P1, "then the normal order resumes");
}

/// Leech Bonder: "This creature enters with two -1/-1 counters on it."
#[test]
fn leech_bonder_enters_with_two_minus_counters() {
    let s = Scenario::new()
        .hand(P0, &[LEECH_BONDER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &LEECH_BONDER, vec![], Payment::from_pool()));
    let bonder = s.find_on_battlefield(P0, &LEECH_BONDER).unwrap();
    assert_eq!(s.power(bonder), Some(1));
    assert_eq!(s.toughness(bonder), Some(1));
}

/// "{U}, {Q}: Move a counter from target creature onto a second target
/// creature." It moves its own -1/-1 counter onto an opponent's creature;
/// ruling: with one target illegal as it resolves, nothing moves.
#[test]
fn leech_bonder_moves_its_counter_and_not_with_an_illegal_target() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[LEECH_BONDER])
        .counters(P0, &LEECH_BONDER, CounterKind::MinusOneMinusOne, 2)
        .battlefield(P1, &[SIEGE_WURM, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bonder = s.find_on_battlefield(P0, &LEECH_BONDER).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let pay_u = Payment::from_pool();
    let s1 = activate(
        &s,
        P0,
        bonder,
        1,
        vec![Target::Object(bonder), Target::Object(wurm)],
        pay_u.clone(),
    )
    .unwrap();
    let s1 = resolve_top(&s1);
    assert_eq!(s1.power(bonder), Some(2));
    assert_eq!(s1.power(wurm), Some(4));
    // Bolt the Bear in response: the second target is gone, nothing moves.
    let s2 = activate(
        &s,
        P0,
        bonder,
        1,
        vec![Target::Object(bonder), Target::Object(bear)],
        pay_u,
    )
    .unwrap();
    let s2 = cast(
        &s2,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s2 = resolve_top(&resolve_top(&s2));
    assert!(s2.object(bear).is_none());
    assert_eq!(s2.power(bonder), Some(1));
}

/// Puca's Mischief: "At the beginning of your upkeep, you may exchange
/// control of target nonland permanent you control and target nonland
/// permanent an opponent controls with equal or lesser mana value." Hill
/// Giant (4) can't be taken for Grizzly Bears (2); Bear Cub (2) can.
#[test]
fn pucas_mischief_exchanges_for_equal_or_lesser_mana_value() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[PUCAS_MISCHIEF, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(s.turn.step, Step::Upkeep);
    assert_prompt_readable("Puca's Mischief targets", &s);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears), Target::Object(giant)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "Hill Giant's mana value is greater"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(cub)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.object(cub).unwrap().controller, P0);
    assert_eq!(s.object(bears).unwrap().controller, P1);
}
