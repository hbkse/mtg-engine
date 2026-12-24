//! Behaviour tests for the colorless cards of Conspiracy (CNS): each test plays the card and
//! checks the result against its Oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Aether Searcher: no name was noted, so its search finds nothing; a
/// library searched is still shuffled, a hand alone isn't.
#[test]
fn aether_searcher_finds_nothing() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[AETHER_SEARCHER, SHOCK])
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS, FOREST, PLAINS])
        .build();
    let s = resolve_top(&play(&s, P0, &AETHER_SEARCHER, vec![]));
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
    let zones = option(&s, P0, 1);
    for zone in 0..3 {
        let mut s = option(&zones, P0, zone);
        if s.pending.is_some() {
            let shock = s.find_in_hand(P0, &SHOCK).unwrap();
            let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
            for id in [shock, giant] {
                let find = GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![id],
                };
                assert!(apply(&s, find, &ApplyFlags::NONE).is_err());
            }
            s = choose(&s, P0, vec![]);
        }
        assert!(s.pending.is_none() && s.stack.is_empty());
        assert_eq!(s.player(P0).library.len(), 4);
        assert_eq!(s.player(P0).hand.len(), 1);
    }
}

/// Canal Dredger: a card from your graveyard, not the opponent's, goes to
/// the bottom of your library.
#[test]
fn canal_dredger_puts_a_card_on_the_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[CANAL_DREDGER])
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, &[SHOCK])
        .library(P0, &[FOREST, PLAINS])
        .build();
    let theirs = s.find_in_graveyard(P1, &SHOCK).unwrap();
    assert!(use_ability(&s, P0, &CANAL_DREDGER, "Put target", vec![obj(theirs)]).is_err());
    let mine = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = use_ability(&s, P0, &CANAL_DREDGER, "Put target", vec![obj(mine)]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(
        find_in_library(&s, P0, &SHOCK),
        s.player(P0).library.last().copied()
    );
}

/// Cogwork Grinder and Lurking Automaton: with nothing removed or noted
/// during a draft, X is 0: they enter with no counters and die.
#[test]
fn drafted_x_is_zero_and_the_0_0_dies() {
    for card in [COGWORK_GRINDER, LURKING_AUTOMATON] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = play(&s, P0, &card, vec![]);
        assert!(s.find_in_graveyard(P0, &card).is_some(), "{card}");
    }
}

/// Cogwork Tracker attacks each combat if able; no player was noted, so
/// that's all that's asked of it.
#[test]
fn cogwork_tracker_must_attack() {
    let s = Scenario::new().battlefield(P0, &[COGWORK_TRACKER]).build();
    let tracker = bf(&s, P0, &COGWORK_TRACKER);
    let s = to_declare_attackers(&s);
    let stay = GameAction::declare_attackers(P0, vec![]).build();
    assert!(apply(&s, stay, &ApplyFlags::NONE).is_err());
    assert!(try_declare_attack(&s, P0, &[tracker], P1).is_ok());
}

/// Deal Broker: draw a card, then discard a card.
#[test]
fn deal_broker_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[DEAL_BROKER])
        .hand(P0, &[FOREST])
        .library(P0, &[SHOCK])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &DEAL_BROKER, "Draw a card", vec![]).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Paliano: ruling: with no color chosen as it was drafted, it can be
/// tapped but adds no mana, not even colorless.
#[test]
fn paliano_taps_for_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[PALIANO_THE_HIGH_CITY])
        .build();
    let s = use_ability(&s, P0, &PALIANO_THE_HIGH_CITY, "Add one mana", vec![]).unwrap();
    assert!(s.stack.is_empty(), "a mana ability");
    assert!(s.object(bf(&s, P0, &PALIANO_THE_HIGH_CITY)).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// A card whose abilities function only during a draft still has them: it
/// isn't a creature "with no abilities" (rule 905.2).
#[test]
fn draft_abilities_are_abilities() {
    let bears = ObjectFilter::creature().with_no_abilities();
    let census = CardDefinition::instant(OracleId::new("test-census"), "Census", "{0}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Aggregate {
                over: Objects::Matching(bears),
                what: Aggregate::Count,
            },
        },
    );
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                AGENT_OF_ACQUISITIONS,
                COGWORK_LIBRARIAN,
                LORE_SEEKER,
                WHISPERGEAR_SNEAK,
                GRIZZLY_BEARS,
            ],
        )
        .card_in_hand(P0, census)
        .build();
    let card = s.find_in_hand_named(P0, "Census").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 21, "only the Grizzly Bears");
}

/// Coercive Portal: at your upkeep, everything but lands if carnage gets more
/// votes, the Portal sacrificed; else a card.
#[test]
fn coercive_portal_brings_carnage_or_homage() {
    let position = Scenario::new()
        .battlefield(P0, &[COERCIVE_PORTAL, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT]);
    let s = resolve_top(&at_upkeep_of(position, P0));
    let carnage = option(&option(&s, P0, 0), P1, 0);
    assert_eq!(carnage.permanents().count(), 1);
    let homage = option(&option(&s, P0, 0), P1, 1);
    assert_eq!(homage.permanents().count(), 4);
    assert_eq!(homage.player(P0).hand.len(), 1);
}
