//! Behaviour tests for the black Nemesis (NEM) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn printed(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional,
        ..Payment::default()
    }
}

fn paying(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

/// The Perchers can block a flyer and nothing else; Battlefield Percher also
/// pumps itself.
#[test]
fn perchers_block_only_flyers() {
    for percher in [BATTLEFIELD_PERCHER, BELBES_PERCHER] {
        for (attacker, can) in [(SERRA_ANGEL, true), (GRIZZLY_BEARS, false)] {
            let percher = percher.clone();
            let s = Scenario::new()
                .step(Step::DeclareAttackers)
                .battlefield(P0, std::slice::from_ref(&attacker))
                .battlefield(P1, std::slice::from_ref(&percher))
                .build();
            let a = bf(&s, P0, &attacker);
            let s = to_declare_blockers(&attack(&s, P0, &[a], P1));
            let p = bf(&s, P1, &percher);
            assert_eq!(try_declare_blocks(&s, P1, &[(p, a)]).is_ok(), can);
        }
    }
}

#[test]
fn battlefield_percher_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEFIELD_PERCHER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let p = bf(&s, P0, &BATTLEFIELD_PERCHER);
    let i = ability_index(&s, p, "gets +1/+1");
    let s = resolve_top(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(p), s.toughness(p)), (Some(3), Some(3)));
}

/// Dark Triumph: with a Swamp, a creature can be sacrificed instead of the
/// mana; without one it can't.
#[test]
fn dark_triumph_sacrifices_instead_of_mana_with_a_swamp() {
    let scenario = |lands: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, lands)
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[DARK_TRIUMPH])
            .build()
    };
    let s = scenario(&[]);
    let cost = printed(vec![AdditionalCost::Sacrifice(bf(&s, P0, &GRIZZLY_BEARS))]);
    assert!(try_cast(&s, P0, &DARK_TRIUMPH, vec![], cost).is_err());

    let s = scenario(&[SWAMP]);
    assert!(try_cast(&s, P0, &DARK_TRIUMPH, vec![], printed(vec![])).is_err());
    let cost = printed(vec![AdditionalCost::Sacrifice(bf(&s, P0, &GRIZZLY_BEARS))]);
    let s = resolve_top(&cast(&s, P0, &DARK_TRIUMPH, vec![], cost));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.power(bf(&s, P0, &HILL_GIANT)), Some(5));
    assert_eq!(s.power(bf(&s, P1, &GRIZZLY_BEARS)), Some(2));
}

/// Divining Witch: the name is chosen as it resolves (ruling); six cards are
/// exiled, then the library is revealed up to the named card, which goes to
/// hand with the rest exiled; a name that isn't there exiles it all.
#[test]
fn divining_witch_digs_for_the_named_card() {
    let s = Scenario::new()
        .battlefield(P0, &[DIVINING_WITCH])
        .hand(P0, &[FOREST])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                PLAINS,
                HILL_GIANT,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Black, 2)
        .build();
    let witch = bf(&s, P0, &DIVINING_WITCH);
    let cost = paying(vec![AdditionalCost::Discard(
        s.find_in_hand(P0, &FOREST).unwrap(),
    )]);
    let s = resolve_top(&activate(&s, P0, witch, 0, vec![], cost).unwrap());
    // Bears is among the top six: naming it finds nothing further down.
    let found = name(&s, P0, "Hill Giant");
    assert!(found.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(exiled_owned_by(&found, P0).len(), 7);
    assert_eq!(found.player(P0).library.len(), 1);
    let gone = name(&s, P0, "Grizzly Bears");
    assert!(gone.player(P0).hand.is_empty());
    assert_eq!(exiled_owned_by(&gone, P0).len(), 9);
    assert!(gone.player(P0).library.is_empty());
}

/// Mind Swords: each player chooses two, then all are exiled (ruling); it
/// too can be cast by sacrificing a creature.
#[test]
fn mind_swords_exiles_two_cards_from_each_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, GRIZZLY_BEARS])
        .hand(P0, &[MIND_SWORDS, HILL_GIANT, FOREST, PLAINS])
        .hand(P1, &[ISLAND, MOUNTAIN, SWAMP])
        .build();
    let cost = printed(vec![AdditionalCost::Sacrifice(bf(&s, P0, &GRIZZLY_BEARS))]);
    let s = resolve_top(&cast(&s, P0, &MIND_SWORDS, vec![], cost));
    let mine = [&HILL_GIANT, &FOREST].map(|c| s.find_in_hand(P0, c).unwrap());
    let s = choose(&s, P0, mine.to_vec());
    assert!(exiled_owned_by(&s, P0).is_empty(), "exiled at once");
    let theirs = [&ISLAND, &SWAMP].map(|c| s.find_in_hand(P1, c).unwrap());
    let s = choose(&s, P1, theirs.to_vec());
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Mind Swords with fewer than two cards: what there is.
#[test]
fn mind_swords_takes_a_short_hand_whole() {
    let s = Scenario::new()
        .hand(P0, &[MIND_SWORDS])
        .hand(P1, &[ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &MIND_SWORDS, vec![], Payment::from_pool()));
    assert!(s.pending.is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

#[test]
fn mind_swords_needs_a_swamp_to_sacrifice_instead() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
        .hand(P0, &[MIND_SWORDS])
        .build();
    let cost = printed(vec![AdditionalCost::Sacrifice(bf(&s, P0, &GRIZZLY_BEARS))]);
    assert!(try_cast(&s, P0, &MIND_SWORDS, vec![], cost).is_err());
}

#[test]
fn massacre_is_free_against_a_plains_with_a_swamp() {
    let scenario = |mine: &[OracleId], theirs: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, theirs)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[MASSACRE])
            .build()
    };
    for (mine, theirs) in [
        (&[SWAMP][..], &[][..]),
        (&[][..], &[PLAINS][..]),
        (&[SWAMP, PLAINS][..], &[][..]),
    ] {
        let s = scenario(mine, theirs);
        assert!(try_cast(&s, P0, &MASSACRE, vec![], printed(vec![])).is_err());
    }
    let s = scenario(&[SWAMP], &[PLAINS]);
    let s = resolve_top(&cast(&s, P0, &MASSACRE, vec![], printed(vec![])));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.toughness(bf(&s, P1, &HILL_GIANT)), Some(1));
}

/// Phyrexian Driver: every other Mercenary, not itself and not others.
#[test]
fn phyrexian_driver_pumps_other_mercenaries() {
    let s = Scenario::new()
        .battlefield(P0, &[SPINELESS_THUG, GRIZZLY_BEARS])
        .battlefield(P1, &[SPINELESS_THUG])
        .hand(P0, &[PHYREXIAN_DRIVER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_DRIVER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.power(bf(&s, P0, &SPINELESS_THUG)), Some(3));
    assert_eq!(s.power(bf(&s, P1, &SPINELESS_THUG)), Some(3));
    assert_eq!(s.power(bf(&s, P0, &PHYREXIAN_DRIVER)), Some(1));
    assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(2));
}

/// Phyrexian Prowler: each fade counter is +1/+1, and spending the last one
/// doesn't sacrifice it.
#[test]
fn phyrexian_prowler_spends_counters_to_grow() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_PROWLER])
        .counters(P0, &PHYREXIAN_PROWLER, CounterKind::fade(), 2)
        .build();
    let prowler = bf(&s, P0, &PHYREXIAN_PROWLER);
    let i = ability_index(&s, prowler, "gets +1/+1");
    let pump = |s: &GameState| activate(s, P0, prowler, i, vec![], Payment::default());
    let s = resolve_top(&pump(&s).unwrap());
    let s = resolve_top(&pump(&s).unwrap());
    assert!(pump(&s).is_err());
    assert_eq!((s.power(prowler), s.toughness(prowler)), (Some(5), Some(5)));
}

/// Parallax Nexus: the opponent chooses the card (ruling), only at sorcery
/// speed; the cards return to their hand when it leaves.
#[test]
fn parallax_nexus_borrows_cards_from_the_opponents_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[PARALLAX_NEXUS])
        .counters(P0, &PARALLAX_NEXUS, CounterKind::fade(), 3)
        .hand(P0, &[NATURALIZE])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let nexus = bf(&s, P0, &PARALLAX_NEXUS);
    let i = ability_index(&s, nexus, "exiles a card from their hand");
    let take = |s: &GameState, p: PlayerId| {
        activate(s, P0, nexus, i, vec![Target::Player(p)], Payment::default())
    };
    assert!(take(&s, P0).is_err(), "an opponent");
    let asked = resolve_top(&take(&s, P1).unwrap());
    let bears = asked.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&asked, P1, vec![bears]);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
    let asked = resolve_top(&take(&s, P1).unwrap());
    let giant = asked.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = choose(&asked, P1, vec![giant]);
    assert!(s.player(P1).hand.is_empty());
    // With the Naturalize on the stack it's no longer sorcery timing.
    let s = cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(nexus)],
        Payment::from_pool(),
    );
    assert!(take(&s, P1).is_err());
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.exile.is_empty());
}

/// Parallax Dementia: +3/+2, and leaving destroys the creature through a
/// regeneration shield.
#[test]
fn parallax_dementia_destroys_its_creature_as_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[DRUDGE_SKELETONS])
        .attached(P0, &PARALLAX_DEMENTIA, P0, &DRUDGE_SKELETONS)
        .counters(P0, &PARALLAX_DEMENTIA, CounterKind::fade(), 1)
        .hand(P0, &[NATURALIZE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let skeletons = bf(&s, P0, &DRUDGE_SKELETONS);
    assert_eq!(
        (s.power(skeletons), s.toughness(skeletons)),
        (Some(4), Some(3))
    );
    let i = ability_index(&s, skeletons, "Regenerate");
    let s = resolve_top(&activate(&s, P0, skeletons, i, vec![], Payment::from_pool()).unwrap());
    let aura = bf(&s, P0, &PARALLAX_DEMENTIA);
    let s = cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &DRUDGE_SKELETONS).is_none());
}

#[test]
fn plague_witch_shrinks_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAGUE_WITCH])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let w = bf(&s, P0, &PLAGUE_WITCH);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, w, "-1/-1");
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(activate(&s, P0, w, i, vec![obj(giant)], Payment::from_pool()).is_err());
    let cost = paying(vec![AdditionalCost::Discard(card)]);
    let s = resolve_top(&activate(&s, P0, w, i, vec![obj(giant)], cost).unwrap());
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(2), Some(2)));
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert!(s.object(w).unwrap().tapped);
}

#[test]
fn rathi_assassin_destroys_only_tapped_nonblack_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[RATHI_ASSASSIN])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, SPINELESS_THUG])
        .mana(P0, ManaType::Black, 3)
        .build();
    let a = bf(&s, P0, &RATHI_ASSASSIN);
    let i = ability_index(&s, a, "Destroy");
    for bad in [HILL_GIANT, SPINELESS_THUG] {
        let t = bf(&s, P1, &bad);
        assert!(activate(&s, P0, a, i, vec![obj(t)], Payment::from_pool()).is_err());
    }
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&activate(&s, P0, a, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// The three Mercenary recruiters: a Mercenary permanent card up to their
/// mana value, and one needn't be found (rulings).
#[test]
fn rathi_mercenaries_recruit_up_to_their_mana_value() {
    for (source, mana, max) in [
        (RATHI_ASSASSIN, 3, 3),
        (RATHI_FIEND, 3, 3),
        (RATHI_INTIMIDATOR, 2, 2),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&source))
            .library(
                P0,
                &[
                    SPINELESS_THUG,
                    RATHI_INTIMIDATOR,
                    RATHI_FIEND,
                    GRIZZLY_BEARS,
                ],
            )
            .mana(P0, ManaType::Black, mana)
            .build();
        let src = bf(&s, P0, &source);
        let i = ability_index(&s, src, "Search your library");
        let s = resolve_top(&activate(&s, P0, src, i, vec![], Payment::from_pool()).unwrap());
        let thug = find_in_library(&s, P0, &SPINELESS_THUG).unwrap();
        for (card, ok) in [
            (SPINELESS_THUG, true),
            (RATHI_INTIMIDATOR, max >= 3),
            (RATHI_FIEND, false),
            (GRIZZLY_BEARS, false),
        ] {
            let id = find_in_library(&s, P0, &card).unwrap();
            let answer = GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            };
            assert_eq!(apply(&s, answer, &ApplyFlags::NONE).is_ok(), ok);
        }
        let none = choose(&s, P0, vec![]);
        assert!(none.find_on_battlefield(P0, &SPINELESS_THUG).is_none());
        let s = choose(&s, P0, vec![thug]);
        assert!(s.find_on_battlefield(P0, &SPINELESS_THUG).is_some());
    }
}

#[test]
fn rathi_fiend_drains_each_player() {
    let s = Scenario::new()
        .hand(P0, &[RATHI_FIEND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &RATHI_FIEND, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
}

#[test]
fn rathi_intimidator_has_fear() {
    let s = Scenario::new()
        .battlefield(P0, &[RATHI_INTIMIDATOR])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &RATHI_INTIMIDATOR), Keyword::Fear));
}

/// Spiteful Bully must target a creature you control; alone, itself
/// (ruling), which kills it.
#[test]
fn spiteful_bully_hits_your_own_creature() {
    let upkeep = |mine: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, mine)
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 3)
            .build();
        advance_until(&s, |s| {
            s.turn.step == Step::Upkeep && !s.stack.is_empty() || s.pending.is_some()
        })
    };
    let s = upkeep(&[SPINELESS_THUG, SPITEFUL_BULLY]);
    let thug = bf(&s, P0, &SPINELESS_THUG);
    let giant = bf(&s, P1, &HILL_GIANT);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(giant)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(thug)]));
    assert!(s.find_on_battlefield(P0, &SPINELESS_THUG).is_none());

    let s = upkeep(&[SPITEFUL_BULLY]);
    let s = match s.pending {
        Some(_) => {
            let bully = bf(&s, P0, &SPITEFUL_BULLY);
            choose_targets(&s, P0, vec![obj(bully)])
        }
        None => s,
    };
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SPITEFUL_BULLY).is_none());
}

#[test]
fn volrath_grows_by_the_discarded_creatures_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLRATH_THE_FALLEN])
        .hand(P0, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let v = bf(&s, P0, &VOLRATH_THE_FALLEN);
    let i = ability_index(&s, v, "+X/+X");
    let land = s.find_in_hand(P0, &FOREST).unwrap();
    let cost = paying(vec![AdditionalCost::Discard(land)]);
    assert!(activate(&s, P0, v, i, vec![], cost).is_err());
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let cost = paying(vec![AdditionalCost::Discard(giant)]);
    let s = resolve_top(&activate(&s, P0, v, i, vec![], cost).unwrap());
    assert_eq!((s.power(v), s.toughness(v)), (Some(10), Some(8)));
}
