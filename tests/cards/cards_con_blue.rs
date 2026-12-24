//! Behaviour tests for the blue Conflux (CON) cards: each test casts,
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

/// Brackwater Elemental: "When this creature attacks or blocks, sacrifice it at the
/// beginning of the next end step. Unearth {2}{U}."
#[test]
fn brackwater_elemental_is_sacrificed_after_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[BRACKWATER_ELEMENTAL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let el = s.find_on_battlefield(P0, &BRACKWATER_ELEMENTAL).unwrap();
    let c = settle(&hit_unblocked(&s, el));
    assert_eq!(c.player(P1).life, 16);
    let d = advance_until(&c, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let d = settle(&d);
    assert!(d.find_on_battlefield(P0, &BRACKWATER_ELEMENTAL).is_none());
    assert!(d.find_in_graveyard(P0, &BRACKWATER_ELEMENTAL).is_some());
}

#[test]
fn brackwater_elemental_blocking_and_unearth() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BRACKWATER_ELEMENTAL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let el = s.find_on_battlefield(P1, &BRACKWATER_ELEMENTAL).unwrap();
    let a = attack(&s, P0, &[bears], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let c = try_declare_blocks(&b, P1, &[(el, bears)]).unwrap();
    let c = settle(&c);
    let d = advance_until(&c, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let d = settle(&d);
    assert!(
        d.find_on_battlefield(P1, &BRACKWATER_ELEMENTAL).is_none(),
        "sacrificed after blocking"
    );
    let u = Scenario::new()
        .graveyard(P0, &[BRACKWATER_ELEMENTAL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = u.find_in_graveyard(P0, &BRACKWATER_ELEMENTAL).unwrap();
    let i = ability_index(&u, card, "Unearth");
    let c = resolve_top(&activate(&u, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let id = c.find_on_battlefield(P0, &BRACKWATER_ELEMENTAL).unwrap();
    assert!(c.has_keyword(id, Keyword::Haste));
}

/// Constricting Tendrils: "Target creature gets -3/-0 until end of turn. Cycling {2}."
#[test]
fn constricting_tendrils_shrinks_power_and_cycles() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CONSTRICTING_TENDRILS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &CONSTRICTING_TENDRILS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((c.power(giant), c.toughness(giant)), (Some(0), Some(3)));
    let card = s.find_in_hand(P0, &CONSTRICTING_TENDRILS).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let d = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(d.find_in_hand(P0, &FOREST).is_some());
}

/// Controlled Instincts: "Enchant red or green creature. Enchanted creature doesn't
/// untap during its controller's untap step."
#[test]
fn controlled_instincts_enchants_red_or_green_only() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .hand(P0, &[CONTROLLED_INSTINCTS])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CONTROLLED_INSTINCTS,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "white creature"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &CONTROLLED_INSTINCTS,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok(),
        "green creature"
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &CONTROLLED_INSTINCTS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let d = advance_until(&c, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    assert!(d.object(giant).unwrap().tapped, "doesn't untap");
}

/// Cumber Stone: "Creatures your opponents control get -1/-0."
#[test]
fn cumber_stone_shrinks_opposing_power() {
    let s = Scenario::new()
        .battlefield(P0, &[CUMBER_STONE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(s.power(giant), Some(2));
    assert_eq!(s.power(bears), Some(2));
}

/// Esperzoa: "Flying. At the beginning of your upkeep, return an artifact you
/// control to its owner's hand." With no other artifact, it returns itself.
#[test]
fn esperzoa_returns_an_artifact_each_upkeep() {
    let build = |extra: &[OracleId]| {
        Scenario::new()
            .turn(3)
            .step(Step::Untap)
            .active_player(P0)
            .battlefield(P0, &[ESPERZOA])
            .battlefield(P0, extra)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let up =
        |s: &GameState| advance_until(s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let alone = settle(&up(&build(&[])));
    let alone = if alone.pending.is_some() {
        let id = alone.find_on_battlefield(P0, &ESPERZOA).unwrap();
        choose(&alone, P0, vec![id])
    } else {
        alone
    };
    assert!(
        alone.find_in_hand(P0, &ESPERZOA).is_some(),
        "returns itself"
    );
    let with = settle(&up(&build(&[SOL_RING])));
    let ring = with.find_on_battlefield(P0, &SOL_RING).unwrap();
    let with = choose(&with, P0, vec![ring]);
    assert!(with.find_in_hand(P0, &SOL_RING).is_some());
    assert!(with.find_on_battlefield(P0, &ESPERZOA).is_some());
}

/// Ethersworn Adjudicator: "Flying. {1}{W}{B}, {T}: Destroy target creature or
/// enchantment. {2}{U}: Untap this creature."
#[test]
fn ethersworn_adjudicator_destroys_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[ETHERSWORN_ADJUDICATOR])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let adj = s.find_on_battlefield(P0, &ETHERSWORN_ADJUDICATOR).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let d = ability_index(&s, adj, "Destroy target creature or enchantment");
    let u = ability_index(&s, adj, "Untap this creature");
    assert!(
        activate(
            &s,
            P0,
            adj,
            d,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err(),
        "an artifact isn't a creature or enchantment"
    );
    let c = resolve_top(
        &activate(
            &s,
            P0,
            adj,
            d,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(c.object(adj).unwrap().tapped);
    let e = resolve_top(&activate(&c, P0, adj, u, vec![], Payment::from_pool()).unwrap());
    assert!(!e.object(adj).unwrap().tapped);
}

/// Faerie Mechanist: "When this creature enters, look at the top three cards of your
/// library. You may reveal an artifact card from among them and put it into your
/// hand. Put the rest on the bottom of your library in any order."
#[test]
fn faerie_mechanist_takes_an_artifact_from_the_top_three() {
    let s = Scenario::new()
        .hand(P0, &[FAERIE_MECHANIST])
        .library(P0, &[FOREST, SOL_RING, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &FAERIE_MECHANIST,
        vec![],
        Payment::from_pool(),
    )));
    let ring = find_in_library(&c, P0, &SOL_RING).unwrap();
    let forest = find_in_library(&c, P0, &FOREST).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an artifact card only"
    );
    let d = choose(&c, P0, vec![ring]);
    assert!(d.find_in_hand(P0, &SOL_RING).is_some());
}

/// Frontline Sage: "Exalted. {U}, {T}: Draw a card, then discard a card."
#[test]
fn frontline_sage_loots_and_has_exalted() {
    let s = Scenario::new()
        .battlefield(P0, &[FRONTLINE_SAGE])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sage = s.find_on_battlefield(P0, &FRONTLINE_SAGE).unwrap();
    let i = ability_index(&s, sage, "Draw a card, then discard");
    let c = resolve_top(&activate(&s, P0, sage, i, vec![], Payment::from_pool()).unwrap());
    let forest = c.find_in_hand(P0, &FOREST).unwrap();
    let c = choose(&c, P0, vec![forest]);
    assert_eq!(c.player(P0).hand.len(), 1);
    assert_eq!(c.player(P0).graveyard.len(), 1);
    let e = Scenario::new()
        .battlefield(P0, &[FRONTLINE_SAGE, GRIZZLY_BEARS])
        .build();
    let bears = e.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let a = attack(&to_declare_attackers(&e), P0, &[bears], P1);
    let a = settle(&a);
    assert_eq!(a.power(bears), Some(3), "exalted");
}

/// Grixis Illusionist: "{T}: Target land you control becomes the basic land type of
/// your choice until end of turn."
#[test]
fn grixis_illusionist_changes_a_land_type() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIXIS_ILLUSIONIST, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let gi = s.find_on_battlefield(P0, &GRIXIS_ILLUSIONIST).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(
        activate(
            &s,
            P0,
            gi,
            0,
            vec![Target::Object(mountain)],
            Payment::default()
        )
        .is_err(),
        "a land you control"
    );
    let c = resolve_top(
        &activate(
            &s,
            P0,
            gi,
            0,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(c.pending.is_some(), "the type is chosen on resolution");
    let c = name(&c, P0, "Mountain");
    let ch = c.characteristics(forest).unwrap();
    assert!(ch.has_subtype("Mountain") && !ch.has_subtype("Forest"));
    assert!(ch.has_type(CardType::Land));
}

/// Inkwell Leviathan: "Trample. Islandwalk. Shroud."
#[test]
fn inkwell_leviathan_has_its_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[INKWELL_LEVIATHAN])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let l = s.find_on_battlefield(P0, &INKWELL_LEVIATHAN).unwrap();
    for k in [Keyword::Trample, Keyword::Islandwalk, Keyword::Shroud] {
        assert!(s.has_keyword(l, k));
    }
    assert_eq!((s.power(l), s.toughness(l)), (Some(7), Some(11)));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(l)],
            Payment::from_pool()
        )
        .is_err(),
        "shroud"
    );
}

/// Master Transmuter: "{U}, {T}, Return an artifact you control to its owner's hand:
/// You may put an artifact card from your hand onto the battlefield."
#[test]
fn master_transmuter_swaps_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_TRANSMUTER, SOL_RING])
        .hand(P0, &[GLASS_GOLEM])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mt = s.find_on_battlefield(P0, &MASTER_TRANSMUTER).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, mt, "Return an artifact");
    let pay = Payment {
        additional: vec![AdditionalCost::Return(ring)],
        ..Payment::from_pool()
    };
    let c = resolve_top(&activate(&s, P0, mt, i, vec![], pay).unwrap());
    let golem = c.find_in_hand(P0, &GLASS_GOLEM).unwrap();
    let c = choose(&c, P0, vec![golem]);
    assert!(c.find_on_battlefield(P0, &GLASS_GOLEM).is_some());
    assert!(c.find_in_hand(P0, &SOL_RING).is_some());
}

/// Parasitic Strix: "Flying. When this creature enters, if you control a black
/// permanent, target player loses 2 life and you gain 2 life."
#[test]
fn parasitic_strix_drains_with_a_black_permanent() {
    let build = |extra: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, extra)
            .hand(P0, &[PARASITIC_STRIX])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build(&[DIMIR_CUTPURSE]);
    let c = resolve_top(&cast(
        &s,
        P0,
        &PARASITIC_STRIX,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    let c = settle(&c);
    assert_eq!((c.player(P1).life, c.player(P0).life), (18, 22));
    let n = build(&[GRIZZLY_BEARS]);
    let n = resolve_top(&cast(
        &n,
        P0,
        &PARASITIC_STRIX,
        vec![],
        Payment::from_pool(),
    ));
    assert!(n.stack.is_empty(), "no trigger without a black permanent");
}

/// Scepter of Insight: "{3}{U}, {T}: Draw a card."
#[test]
fn scepter_of_insight_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SCEPTER_OF_INSIGHT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let sc = s.find_on_battlefield(P0, &SCEPTER_OF_INSIGHT).unwrap();
    let c = resolve_top(&activate(&s, P0, sc, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(c.player(P0).hand.len(), 1);
}

/// Scornful Aether-Lich: "{W}{B}: This creature gains fear and vigilance until end
/// of turn."
#[test]
fn scornful_aether_lich_gains_fear_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[SCORNFUL_AETHER_LICH])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let l = s.find_on_battlefield(P0, &SCORNFUL_AETHER_LICH).unwrap();
    let c = resolve_top(&activate(&s, P0, l, 0, vec![], Payment::from_pool()).unwrap());
    assert!(c.has_keyword(l, Keyword::Fear) && c.has_keyword(l, Keyword::Vigilance));
}

/// Telemin Performance: "Target opponent reveals cards from the top of their library
/// until they reveal a creature card. That player puts all noncreature cards revealed
/// this way into their graveyard, then you put the creature card onto the battlefield
/// under your control."
#[test]
fn telemin_performance_steals_the_first_creature() {
    let s = Scenario::new()
        .hand(P0, &[TELEMIN_PERFORMANCE])
        .library(P1, &[FOREST, SOL_RING, HILL_GIANT, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &TELEMIN_PERFORMANCE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert!(
        c.find_on_battlefield(P0, &HILL_GIANT).is_some(),
        "under your control"
    );
    assert_eq!(c.player(P1).graveyard.len(), 2, "the noncreature cards");
    assert_eq!(c.player(P1).library.len(), 1);
    let n = Scenario::new()
        .hand(P0, &[TELEMIN_PERFORMANCE])
        .library(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let n = settle(&resolve_top(&cast(
        &n,
        P0,
        &TELEMIN_PERFORMANCE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert_eq!(n.player(P1).library.len(), 0);
    assert_eq!(n.player(P1).graveyard.len(), 2);
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Traumatic Visions counters a spell; basic landcycling {1}{U} searches for
/// a basic land card (and you may find none).
#[test]
fn traumatic_visions_counters_and_basic_landcycles() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[TRAUMATIC_VISIONS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 5)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let t = resolve_stack(&cast(
        &s,
        P0,
        &TRAUMATIC_VISIONS,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P0).life, 20);
    // Basic landcycling.
    let s = Scenario::new()
        .hand(P0, &[TRAUMATIC_VISIONS])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &TRAUMATIC_VISIONS).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let t = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    // Only basic lands (not the Bears).
    assert_eq!(candidates.len(), 2);
    let island = candidates
        .iter()
        .copied()
        .find(|c| t.object(*c).unwrap().card.name == "Island")
        .unwrap();
    let t = choose(&t, P0, vec![island]);
    assert!(t.find_in_hand(P0, &ISLAND).is_some());
    assert!(t.find_in_hand(P0, &TRAUMATIC_VISIONS).is_none());
}

/// View from Above: flying until end of turn; with a white permanent it
/// returns to your hand, otherwise it goes to the graveyard; with an illegal
/// target it does nothing and goes to the graveyard.
#[test]
fn view_from_above_returns_with_a_white_permanent() {
    let setup = |white: bool| {
        let mut mine = vec![GRIZZLY_BEARS];
        if white {
            mine.push(SAVANNAH_LIONS);
        }
        Scenario::new()
            .battlefield(P0, &mine)
            .hand(P0, &[VIEW_FROM_ABOVE])
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    for white in [true, false] {
        let s = setup(white);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let t = resolve_top(&cast(
            &s,
            P0,
            &VIEW_FROM_ABOVE,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        assert!(t.has_keyword(bears, Keyword::Flying));
        assert_eq!(t.find_in_hand(P0, &VIEW_FROM_ABOVE).is_some(), white);
        assert_eq!(t.find_in_graveyard(P0, &VIEW_FROM_ABOVE).is_some(), !white);
    }
    // The target dies in response: nothing happens, the spell is binned.
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[VIEW_FROM_ABOVE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &VIEW_FROM_ABOVE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let t = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_in_graveyard(P0, &VIEW_FROM_ABOVE).is_some());
    assert!(t.find_in_hand(P0, &VIEW_FROM_ABOVE).is_none());
}

/// Worldly Counsel: look at the top X cards (X the basic land types among
/// your lands, not the number of lands), take one, the rest go to the
/// bottom.
#[test]
fn worldly_counsel_looks_at_domain_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, ISLAND])
        .hand(P0, &[WORLDLY_COUNSEL])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &WORLDLY_COUNSEL,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the choice, got {:?}", t.pending);
    };
    // Two basic land types (Forest, Island): two cards, not three lands.
    assert_eq!(candidates.len(), 2);
    let giant = find_in_library(&t, P0, &HILL_GIANT).unwrap();
    assert!(candidates.contains(&giant));
    let mut t = choose(&t, P0, vec![giant]);
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = t.pending.clone()
    {
        t = choose(&t, P0, cards);
    }
    assert!(t.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(t.player(P0).library.len(), 3);
    // The Bears went to the bottom.
    let last = *t.player(P0).library.last().unwrap();
    let bottom = t.object(last).unwrap().card.name.clone();
    assert!(bottom == "Grizzly Bears" || bottom == "Swamp");
    assert_eq!(
        t.object(t.player(P0).library[0]).unwrap().card.name,
        "Savannah Lions"
    );
}
