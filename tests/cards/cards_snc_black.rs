//! Streets of New Capenna, black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Paid with these sources, for the blitz cost (rule 702.152a).
fn blitz(sources: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Blitz),
        ..Payment::tap(sources)
    }
}

/// Girder Goons: blitzed, it has haste; sacrificed at the end step, it
/// makes a tapped 2/2 Rogue and draws a card.
#[test]
fn girder_goons_blitzed_leaves_a_rogue_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 4])
        .hand(P0, &[GIRDER_GOONS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(&s, P0, &GIRDER_GOONS, vec![], blitz(&swamps)));
    let goons = s.find_on_battlefield(P0, &GIRDER_GOONS).unwrap();
    assert!(s.has_keyword(goons, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &GIRDER_GOONS).is_some());
    let rogue = s
        .find_on_battlefield_named(P0, "Rogue Token")
        .expect("a Rogue token");
    assert!(s.object(rogue).unwrap().tapped);
    assert_eq!((s.power(rogue), s.toughness(rogue)), (Some(2), Some(2)));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Girder Goons cast for its mana cost: no haste, it stays.
#[test]
fn girder_goons_cast_normally_stays() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 5])
        .hand(P0, &[GIRDER_GOONS])
        .unknown_library(P1, 5)
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(&s, P0, &GIRDER_GOONS, vec![], Payment::tap(&swamps)));
    let goons = s.find_on_battlefield(P0, &GIRDER_GOONS).unwrap();
    assert!(!s.has_keyword(goons, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GIRDER_GOONS).is_some());
}

/// Night Clubber: entering, the opponent's creatures get -1/-1 until end
/// of turn; blitz {2}{B}.
#[test]
fn night_clubber_shrinks_the_opponents_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 3])
        .battlefield(P1, &[BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[NIGHT_CLUBBER])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = cast(&s, P0, &NIGHT_CLUBBER, vec![], blitz(&swamps));
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(1), Some(1)));
    let clubber = s.find_on_battlefield(P0, &NIGHT_CLUBBER).unwrap();
    assert_eq!((s.power(clubber), s.toughness(clubber)), (Some(2), Some(2)));
    assert!(s.has_keyword(clubber, Keyword::Haste));
}

/// Tenacious Underdog: cast from the graveyard for its blitz cost ({2}{B}{B}
/// and 2 life), but not for its mana cost.
#[test]
fn tenacious_underdog_blitzes_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 4])
        .graveyard(P0, &[TENACIOUS_UNDERDOG])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let card = s.find_in_graveyard(P0, &TENACIOUS_UNDERDOG).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&swamps[..2])).is_err());
    let s = cast_from(&s, P0, card, vec![], blitz(&swamps)).unwrap();
    assert_eq!(s.player(P0).life, 18, "paid 2 life");
    let s = resolve_top(&s);
    let dog = s.find_on_battlefield(P0, &TENACIOUS_UNDERDOG).unwrap();
    assert!(s.has_keyword(dog, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &TENACIOUS_UNDERDOG).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Dusk Mangler: its additional cost is one of sacrificing a creature,
/// discarding a card or paying 4 life (named by `AdditionalCost::OneOf`).
#[test]
fn dusk_mangler_pays_one_of_three_additional_costs() {
    let s = Scenario::new()
        .hand(P0, &[DUSK_MANGLER, FOREST])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P0, &[SWAMP; 7])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let paying = |extra: Vec<AdditionalCost>| Payment {
        additional: extra,
        ..Payment::tap(&swamps)
    };
    let sac = try_cast(
        &s,
        P0,
        &DUSK_MANGLER,
        vec![],
        paying(vec![
            AdditionalCost::OneOf(0),
            AdditionalCost::Sacrifice(cub),
        ]),
    )
    .unwrap();
    assert!(sac.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let dis = try_cast(
        &s,
        P0,
        &DUSK_MANGLER,
        vec![],
        paying(vec![
            AdditionalCost::OneOf(1),
            AdditionalCost::Discard(forest),
        ]),
    )
    .unwrap();
    assert!(dis.find_in_graveyard(P0, &FOREST).is_some());
    let life = try_cast(
        &s,
        P0,
        &DUSK_MANGLER,
        vec![],
        paying(vec![AdditionalCost::OneOf(2)]),
    )
    .unwrap();
    assert_eq!(life.player(P0).life, 16);
    assert!(
        try_cast(&s, P0, &DUSK_MANGLER, vec![], paying(vec![])).is_err(),
        "the additional cost isn't optional"
    );
}

/// Dusk Mangler: entering, each opponent sacrifices a creature, discards a
/// card and loses 4 life.
#[test]
fn dusk_mangler_enters_and_punishes_each_opponent() {
    let s = Scenario::new()
        .hand(P0, &[DUSK_MANGLER])
        .battlefield(P0, &[SWAMP; 7])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P1, &[FOREST])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUSK_MANGLER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::OneOf(2)],
            ..Payment::tap(&swamps)
        },
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(s.player(P1).life, 16);
}

/// Incriminate: the player controlling both targets sacrifices one of
/// them of their choice.
#[test]
fn incriminate_makes_that_player_sacrifice_one_of_them() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[INCRIMINATE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let incriminate = s.find_in_hand(P0, &INCRIMINATE).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            incriminate,
            vec![Target::Object(cub), Target::Object(grizzly)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { player: P1, .. })),
        "{:?}",
        s.pending
    );
    let s = choose(&s, P1, vec![grizzly]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// Crooked Custodian enters tapped.
#[test]
fn crooked_custodian_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[CROOKED_CUSTODIAN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CROOKED_CUSTODIAN,
        vec![],
        Payment::from_pool(),
    ));
    let id = s.find_on_battlefield(P0, &CROOKED_CUSTODIAN).unwrap();
    assert!(s.object(id).unwrap().tapped);
}

/// Midnight Assassin has flying and deathtouch.
#[test]
fn midnight_assassin_flies_with_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[MIDNIGHT_ASSASSIN])
        .build();
    let id = s.find_on_battlefield(P0, &MIDNIGHT_ASSASSIN).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Deathtouch));
}

/// Cutthroat Contender: paying 1 life gives +1/+0, once each turn.
#[test]
fn cutthroat_contender_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CUTTHROAT_CONTENDER])
        .build();
    let id = s.find_on_battlefield(P0, &CUTTHROAT_CONTENDER).unwrap();
    let pump = ability_index(&s, id, "Pay 1 life");
    let s = resolve_top(&activate(&s, P0, id, pump, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 19);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
    assert!(
        activate(&s, P0, id, pump, vec![], Payment::default()).is_err(),
        "only once each turn"
    );
}

/// Maestros Initiate: from the graveyard, {4}{U/R} and exiling it draws two
/// cards then discards one; either hybrid half pays; not from the battlefield.
#[test]
fn maestros_initiate_loots_from_the_graveyard() {
    for hybrid in [ManaType::Blue, ManaType::Red] {
        let s = Scenario::new()
            .graveyard(P0, &[MAESTROS_INITIATE])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Black, 4)
            .mana(P0, hybrid, 1)
            .build();
        let id = s.find_in_graveyard(P0, &MAESTROS_INITIATE).unwrap();
        let ix = ability_index(&s, id, "Draw two cards");
        let s = resolve_top(&activate(&s, P0, id, ix, vec![], Payment::default()).unwrap());
        assert_eq!(s.player(P0).hand.len(), 2);
        assert!(
            matches!(s.pending, Some(Decision::EffectChoice { player: P0, .. })),
            "{:?}",
            s.pending
        );
        let discarded = s.player(P0).hand[0];
        let s = choose(&s, P0, vec![discarded]);
        assert_eq!(s.player(P0).hand.len(), 1);
        assert!(
            s.find_in_graveyard(P0, &MAESTROS_INITIATE).is_none(),
            "exiled as a cost"
        );
    }
    let s = Scenario::new()
        .hand(P0, &[MAESTROS_INITIATE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 5)
        .build();
    let id = s.find_in_hand(P0, &MAESTROS_INITIATE).unwrap();
    let ix = ability_index(&s, id, "Draw two cards");
    assert!(activate(&s, P0, id, ix, vec![], Payment::default()).is_err());
}

/// Demon's Due: scry 2, draw two cards, lose 2 life.
#[test]
fn demons_due_scries_draws_and_costs_life() {
    let s = Scenario::new()
        .hand(P0, &[DEMONS_DUE])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &DEMONS_DUE, vec![], Payment::from_pool()));
    assert!(s.pending.is_some(), "scry 2 asks");
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(s.player(P0).life, 18);
}

/// Whack: -4/-4, and {3} cheaper when it targets a white creature.
#[test]
fn whack_costs_less_against_a_white_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[WHACK])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WHACK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "a green creature gets no discount"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHACK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "4/4 gets -4/-4"
    );
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[WHACK])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHACK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Deal Gone Bad: -3/-3 on the creature and the target player mills three.
#[test]
fn deal_gone_bad_shrinks_and_mills() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DEAL_GONE_BAD])
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEAL_GONE_BAD,
        vec![Target::Object(bears), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 4);
}

/// Shadow of Mortality costs {X} less, X being how far your life is below
/// your starting life total.
#[test]
fn shadow_of_mortality_costs_less_when_life_is_low() {
    let build = |life| {
        Scenario::new()
            .life(P0, life)
            .hand(P0, &[SHADOW_OF_MORTALITY])
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let s = build(10);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHADOW_OF_MORTALITY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SHADOW_OF_MORTALITY).is_some());
    for life in [20, 25, 16] {
        assert!(
            try_cast(
                &build(life),
                P0,
                &SHADOW_OF_MORTALITY,
                vec![],
                Payment::from_pool()
            )
            .is_err(),
            "life {life}"
        );
    }
}

/// Vampire Scrivener grows when you gain or lose life during your turn, not
/// during an opponent's.
#[test]
fn vampire_scrivener_grows_on_your_turn_only() {
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRE_SCRIVENER])
        .hand(P0, &[REVITALIZE, DEMONS_DUE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 4)
        .build();
    let scrivener = s.find_on_battlefield(P0, &VAMPIRE_SCRIVENER).unwrap();
    let mut s = cast(&s, P0, &REVITALIZE, vec![], Payment::from_pool());
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.power(scrivener), Some(3), "gained life");
    let mut s = cast(&s, P0, &DEMONS_DUE, vec![], Payment::from_pool());
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    let s = keep_all(&s);
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.power(scrivener), Some(4), "lost life");

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VAMPIRE_SCRIVENER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let scrivener = s.find_on_battlefield(P0, &VAMPIRE_SCRIVENER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
    assert!(s.stack.is_empty(), "no trigger on their turn");
    assert_eq!(s.power(scrivener), Some(2));
}

/// Angel of Suffering: damage to you is prevented and you mill twice that
/// many cards; damage to an opponent isn't touched.
#[test]
fn angel_of_suffering_turns_damage_into_milling() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGEL_OF_SUFFERING])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P0)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P0).library.len(), 4, "milled 6");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Shakedown Heavy: the defending player may have you draw a card; if they
/// do, it untaps and is removed from combat. Declining leaves it attacking.
#[test]
fn shakedown_heavy_attack_trigger() {
    for accept in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SHAKEDOWN_HEAVY])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let heavy = s.find_on_battlefield(P0, &SHAKEDOWN_HEAVY).unwrap();
        let s = attack(&s, P0, &[heavy], P1);
        let s = resolve_top(&s);
        assert!(
            matches!(s.pending, Some(Decision::EffectChoice { player: P1, .. })),
            "{:?}",
            s.pending
        );
        let s = option(&s, P1, usize::from(accept));
        let o = s.object(heavy).unwrap();
        if accept {
            assert_eq!(s.player(P0).hand.len(), 1);
            assert!(!o.tapped);
            assert!(o.attacking.is_none(), "removed from combat");
        } else {
            assert_eq!(s.player(P0).hand.len(), 0);
            assert!(o.tapped);
            assert!(o.attacking.is_some());
        }
    }
}

/// Revel Ruiner has menace and connives when it enters.
#[test]
fn revel_ruiner_connives() {
    let s = Scenario::new()
        .hand(P0, &[REVEL_RUINER])
        .library(P0, &[SERRA_ANGEL, FOREST, FOREST])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &REVEL_RUINER,
        vec![],
        Payment::from_pool(),
    )));
    let ruiner = s.find_on_battlefield(P0, &REVEL_RUINER).unwrap();
    assert!(s.has_keyword(ruiner, Keyword::Menace));
    // Drew Serra Angel; discarding it (a nonland card) adds a counter.
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert_eq!((s.power(ruiner), s.toughness(ruiner)), (Some(4), Some(2)));
}

/// Raffine's Silencer: connives on entering; dying, it gives target
/// opponent's creature -X/-X where X is its power.
#[test]
fn raffines_silencer_connives_and_shrinks_on_death() {
    let s = Scenario::new()
        .hand(P0, &[RAFFINES_SILENCER, FOREST])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 3)
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RAFFINES_SILENCER,
        vec![],
        Payment::from_pool(),
    )));
    let silencer = s.find_on_battlefield(P0, &RAFFINES_SILENCER).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.power(silencer), Some(1), "discarded a land: no counter");
    // Grow it, then kill it: X is the power it had.
    let s = Scenario::new()
        .battlefield(P0, &[RAFFINES_SILENCER])
        .counters(P0, &RAFFINES_SILENCER, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let silencer = s.find_on_battlefield(P0, &RAFFINES_SILENCER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(silencer)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &RAFFINES_SILENCER).is_some());
    assert!(
        s.find_in_graveyard(P1, &BEAR_CUB).is_some(),
        "-2/-2 kills a 2/2"
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Body Launderer connives when another nontoken creature you control dies,
/// but not when a token does.
#[test]
fn body_launderer_connives_for_nontoken_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BODY_LAUNDERER, BEAR_CUB])
        .hand(P0, &[WHACK, FOREST])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let launderer = s.find_on_battlefield(P0, &BODY_LAUNDERER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHACK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).expect("drew a card");
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.power(launderer), Some(4), "nonland discarded: a counter");

    let s = Scenario::new()
        .battlefield(P0, &[BODY_LAUNDERER])
        .permanent(
            P0,
            cards::token(&cards::token_ids::OGRE_WARRIOR).expect("Ogre Warrior token"),
        )
        .hand(P0, &[WHACK])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let ogre = s
        .find_on_battlefield_named(P0, "Ogre Warrior Token")
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHACK,
        vec![Target::Object(ogre)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none(), "no trigger");
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Body Launderer dying returns another non-Rogue creature card with power
/// no greater than its own (as it last existed) from your graveyard.
#[test]
fn body_launderer_returns_a_smaller_non_rogue_creature_when_it_dies() {
    let build = |counters: u32| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[BODY_LAUNDERER])
            .graveyard(
                P0,
                &[
                    GRIZZLY_BEARS,
                    SERRA_ANGEL,
                    CROOKED_CUSTODIAN,
                    ANGEL_OF_SUFFERING,
                ],
            )
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2);
        if counters > 0 {
            sc = sc.counters(P0, &BODY_LAUNDERER, CounterKind::PlusOnePlusOne, counters);
        }
        let mut s = sc.build();
        let launderer = s.find_on_battlefield(P0, &BODY_LAUNDERER).unwrap();
        // Burn it down (a 4/4 takes two Bolts): its power as it dies is
        // what the trigger compares with.
        while s.find_on_battlefield(P0, &BODY_LAUNDERER).is_some() {
            s = resolve_top(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Object(launderer)],
                Payment::from_pool(),
            ));
        }
        assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
        s
    };
    let try_target = |s: &GameState, card: &OracleId| {
        let id = s.find_in_graveyard(P0, card).unwrap();
        apply(
            s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            },
            &ApplyFlags::NONE,
        )
    };
    // A 3/3: power 3 or less, not a Rogue, not itself.
    let s = build(0);
    assert!(try_target(&s, &SERRA_ANGEL).is_err(), "power 4");
    assert!(try_target(&s, &CROOKED_CUSTODIAN).is_err(), "a Rogue");
    assert!(try_target(&s, &ANGEL_OF_SUFFERING).is_err(), "power 5");
    assert!(try_target(&s, &BODY_LAUNDERER).is_err(), "another creature");
    let s = resolve_top(&try_target(&s, &GRIZZLY_BEARS).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // A 4/4 as it died: power 4 is allowed now.
    let s = build(1);
    let s = resolve_top(&try_target(&s, &SERRA_ANGEL).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Cut of the Profits: draw X cards, lose X life; casualty 3 copies it.
#[test]
fn cut_of_the_profits_draws_and_loses_x() {
    let build = || {
        Scenario::new()
            .hand(P0, &[CUT_OF_THE_PROFITS])
            .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
            .unknown_library(P0, 10)
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &CUT_OF_THE_PROFITS,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);

    let s = build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let paying = |id| Payment {
        additional: vec![AdditionalCost::Casualty(id)],
        ..Payment::default()
    };
    let card = s.find_in_hand(P0, &CUT_OF_THE_PROFITS).unwrap();
    let cast_with = |s: &GameState, id| {
        apply(
            s,
            GameAction::cast(P0, card).x(2).payment(paying(id)).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_with(&s, cub).is_err(), "power 2 is too little");
    let s = cast_with(&s, angel).unwrap();
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.player(P0).hand.len(), 4, "the copy draws X too");
    assert_eq!(s.player(P0).life, 16);
}

/// Illicit Shipment tutors any card; casualty 3 copies it.
#[test]
fn illicit_shipment_searches_for_any_card() {
    let s = Scenario::new()
        .hand(P0, &[ILLICIT_SHIPMENT])
        .battlefield(P0, &[SERRA_ANGEL])
        .library(P0, &[FOREST, FOREST, BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ILLICIT_SHIPMENT,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Casualty(angel)],
            ..Payment::default()
        },
    ));
    // The copy resolves first (its trigger put it above the spell).
    let s = resolve_top(&s);
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Join the Maestros: a 4/3 black Ogre Warrior; with casualty 2, two.
#[test]
fn join_the_maestros_makes_ogres() {
    let s = Scenario::new()
        .hand(P0, &[JOIN_THE_MAESTROS])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &JOIN_THE_MAESTROS,
        vec![],
        Payment::from_pool(),
    ));
    let ogres = |s: &GameState| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Ogre Warrior Token")
            .map(|o| o.id)
            .collect()
    };
    assert_eq!(ogres(&plain).len(), 1);
    let ogre = ogres(&plain)[0];
    assert_eq!(
        (plain.power(ogre), plain.toughness(ogre)),
        (Some(4), Some(3))
    );
    let with = cast(
        &s,
        P0,
        &JOIN_THE_MAESTROS,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Casualty(cub)],
            ..Payment::default()
        },
    );
    let with = resolve_top(&resolve_top(&resolve_top(&with)));
    assert_eq!(ogres(&with).len(), 2);
}

/// Dig Up the Body: mill two, then you may return a creature card from your
/// graveyard (any, not only a milled one) to your hand.
#[test]
fn dig_up_the_body_mills_then_returns_a_creature() {
    let build = || {
        Scenario::new()
            .hand(P0, &[DIG_UP_THE_BODY])
            .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
            .library(P0, &[SERRA_ANGEL, FOREST, FOREST])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = resolve_top(&cast(
        &build(),
        P0,
        &DIG_UP_THE_BODY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&cast(
        &build(),
        P0,
        &DIG_UP_THE_BODY,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 0, "a may: returned nothing");
}

/// Grisly Sigil: 1 damage and 1 life, or 3 and 3 when the target was dealt
/// noncombat damage this turn.
#[test]
fn grisly_sigil_scales_with_noncombat_damage() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[GRISLY_SIGIL, LIGHTNING_BOLT])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRISLY_SIGIL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.object(angel).unwrap().damage, 1);

    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 3);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRISLY_SIGIL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "6 damage");
}

/// Grisly Sigil: damage dealt in combat doesn't count as noncombat.
#[test]
fn grisly_sigil_ignores_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[GRISLY_SIGIL])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.pending.is_some());
    assert!(matches!(s.pending, Some(Decision::DeclareBlockers { .. })));
    let s = block(&s, P1, angel, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.object(angel).unwrap().damage, 2, "combat damage");
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRISLY_SIGIL,
        vec![Target::Object(angel)],
        Payment::tap(&[swamp]),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 3, "2 + 1, not 2 + 3");
    assert_eq!(s.player(P0).life, 21);
}

/// Rogues' Gallery: one target creature card per color, from the graveyard
/// to the hand; a card can't be chosen twice, and the color must match.
#[test]
fn rogues_gallery_returns_one_card_per_color() {
    let s = Scenario::new()
        .hand(P0, &[ROGUES_GALLERY])
        .graveyard(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, SILVERQUILL_THE_DISPUTANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let dispu = s.find_in_graveyard(P0, &SILVERQUILL_THE_DISPUTANT).unwrap();
    let t = Target::Object;
    let u = Target::Unchosen;
    assert!(
        try_cast(
            &s,
            P0,
            &ROGUES_GALLERY,
            vec![t(angel), u, t(dispu), u, t(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "Serra Angel isn't green"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &ROGUES_GALLERY,
            vec![t(dispu), u, t(dispu), u, u],
            Payment::from_pool()
        )
        .is_err(),
        "one card can't be chosen twice"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROGUES_GALLERY,
        vec![t(angel), u, t(dispu), u, t(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SILVERQUILL_THE_DISPUTANT).is_some());
}

/// Graveyard Shift returns a creature card from your graveyard to the
/// battlefield, and has flash with five or more mana values among cards in
/// your graveyard.
#[test]
fn graveyard_shift_has_flash_with_five_mana_values() {
    let build = |graveyard: &[OracleId]| {
        Scenario::new()
            .step(Step::End)
            .hand(P0, &[GRAVEYARD_SHIFT])
            .graveyard(P0, graveyard)
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    // Mana values 0, 1, 2, 3, 4.
    let five = [
        FOREST,
        LIGHTNING_BOLT,
        GRIZZLY_BEARS,
        MAESTROS_INITIATE,
        DEMONS_DUE,
    ];
    let s = build(&five);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAVEYARD_SHIFT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Only four different values: no flash at the end step.
    let four = [
        FOREST,
        LIGHTNING_BOLT,
        GRIZZLY_BEARS,
        MAESTROS_INITIATE,
        BEAR_CUB,
    ];
    let s = build(&four);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GRAVEYARD_SHIFT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Without flash it's a sorcery: fine in a main phase.
    let s = Scenario::new()
        .hand(P0, &[GRAVEYARD_SHIFT])
        .graveyard(P0, &four)
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAVEYARD_SHIFT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Extract the Truth, first mode: you may choose a creature, enchantment or
/// planeswalker card from their revealed hand; they discard it.
#[test]
fn extract_the_truth_discards_a_nonland_permanent_card() {
    let build = || {
        Scenario::new()
            .hand(P0, &[EXTRACT_THE_TRUTH])
            .hand(P1, &[BEAR_CUB, FOREST, LIGHTNING_BOLT, CEMETERY_TAMPERING])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &EXTRACT_THE_TRUTH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P0, .. })
    ));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    for illegal in [forest, bolt] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![illegal]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "only creature, enchantment or planeswalker cards"
        );
    }
    let tampering = s.find_in_hand(P1, &CEMETERY_TAMPERING).unwrap();
    let after = choose(&s, P0, vec![tampering]);
    assert!(after.find_in_graveyard(P1, &CEMETERY_TAMPERING).is_some());
    assert_eq!(after.player(P1).hand.len(), 3);
    // "You may": choosing nothing discards nothing.
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P1).hand.len(), 4);
}

/// Extract the Truth, second mode: the opponent sacrifices an enchantment of
/// their choice.
#[test]
fn extract_the_truth_makes_them_sacrifice_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[EXTRACT_THE_TRUTH])
        .battlefield(P1, &[CEMETERY_TAMPERING, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &EXTRACT_THE_TRUTH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_graveyard(P1, &CEMETERY_TAMPERING).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Sanguine Spy: menace and lifelink; {1}, sacrifice another creature:
/// surveil 1 (not itself).
#[test]
fn sanguine_spy_sacrifices_another_creature_to_surveil() {
    let s = Scenario::new()
        .battlefield(P0, &[SANGUINE_SPY, BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let spy = s.find_on_battlefield(P0, &SANGUINE_SPY).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(spy, Keyword::Menace));
    assert!(s.has_keyword(spy, Keyword::Lifelink));
    let ix = ability_index(&s, spy, "Surveil 1");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, spy, ix, vec![], sac(spy)).is_err(),
        "another"
    );
    let s = resolve_top(&activate(&s, P0, spy, ix, vec![], sac(cub)).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = keep_all(&s);
    assert!(s.find_on_battlefield(P0, &SANGUINE_SPY).is_some());
}

/// Sanguine Spy's end step trigger: only with five or more mana values among
/// cards in your graveyard; you may pay 2 life to draw a card.
#[test]
fn sanguine_spy_end_step_draw() {
    let build = |graveyard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[SANGUINE_SPY])
            .graveyard(P0, graveyard)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let five = [
        FOREST,
        LIGHTNING_BOLT,
        GRIZZLY_BEARS,
        MAESTROS_INITIATE,
        DEMONS_DUE,
    ];
    let s = through_end_step(&build(&five));
    assert!(s.pending.is_some(), "asks whether to pay 2 life");
    let paid = pay(&s, P0, Some(Payment::default()));
    assert_eq!(paid.player(P0).life, 18);
    assert_eq!(paid.player(P0).hand.len(), 1);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 20);
    assert_eq!(declined.player(P0).hand.len(), 0);
    let four = [
        FOREST,
        LIGHTNING_BOLT,
        GRIZZLY_BEARS,
        MAESTROS_INITIATE,
        BEAR_CUB,
    ];
    let s = through_end_step(&build(&four));
    assert!(s.pending.is_none() && s.stack.is_empty(), "no trigger");
    assert_eq!(s.player(P0).life, 20);
}

/// Cemetery Tampering: hideaway 5; at your upkeep you may mill three, then
/// with twenty or more cards in your graveyard you may play the exiled card
/// for free. The second part doesn't depend on having milled.
#[test]
fn cemetery_tampering_plays_the_hidden_card_with_twenty_cards() {
    // The state at the resolution of the upkeep trigger on the next turn
    // but one (P0's turn 3).
    let upkeep = |graveyard: usize| {
        let s = Scenario::new()
            .hand(P0, &[CEMETERY_TAMPERING])
            .graveyard(P0, &vec![FOREST; graveyard])
            .library(P0, &[BEAR_CUB, FOREST, FOREST, FOREST, FOREST])
            .unknown_library(P0, 30)
            .unknown_library(P1, 30)
            .mana(P0, ManaType::Black, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CEMETERY_TAMPERING,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
        let s = choose(&s, P0, vec![cub]);
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        resolve_top(&s)
    };
    // 17 cards: milling three makes twenty.
    let s = upkeep(17);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).graveyard.len(), 20);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
    let cub = exiled(&s, &BEAR_CUB);
    let s = resolve_top(&cast_from(&s, P0, cub, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // 16 cards: nineteen after milling, no play.
    let s = upkeep(16);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).graveyard.len(), 19);
    assert!(s.pending.is_none());
    // Twenty already and declining the mill: still may play it.
    let s = upkeep(20);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).graveyard.len(), 20);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
}
