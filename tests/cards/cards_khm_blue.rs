//! Behaviour tests for the blue Kaldheim (KHM) cards, each checked against
//! its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn refused_targets(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Answers the "put the rest on the bottom in any order" decision, if any.
fn order_rest(s: &GameState) -> GameState {
    match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, P0, cards),
        _ => s.clone(),
    }
}

fn hand_has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

/// Foretells `card` from P0's hand (a special action for {2}, 702.143b) and
/// moves to P0's next turn, where its lands are untapped again.
fn foretold_next_turn(s: &GameState, card: &OracleId, pay: &[ObjectId]) -> (GameState, ObjectId) {
    let hand_card = s.find_in_hand(P0, card).unwrap();
    let s = act(
        s,
        GameAction::Foretell {
            player: P0,
            card: hand_card,
            payment: Payment::tap(pay),
        },
    );
    let id = exiled(&s, card);
    assert!(s.object(id).unwrap().face_down);
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    (g.s, id)
}

fn foretell_payment(lands: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::tap(lands)
    }
}

/// Alrund's Epiphany: "Create two 1/1 blue Bird creature tokens with flying.
/// Take an extra turn after this one. Exile Alrund's Epiphany."
#[test]
fn alrunds_epiphany_makes_two_birds_and_takes_an_extra_turn() {
    let s = Scenario::new()
        .hand(P0, &[ALRUNDS_EPIPHANY])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALRUNDS_EPIPHANY,
        vec![],
        Payment::from_pool(),
    ));
    let birds: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Bird Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(birds.len(), 2);
    assert!(birds.iter().all(|b| s.has_keyword(*b, Keyword::Flying)));
    exiled(&s, &ALRUNDS_EPIPHANY);
    assert!(s.find_in_graveyard(P0, &ALRUNDS_EPIPHANY).is_none());
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P0, "the extra turn is P0's");
}

/// Augury Raven: "Flying. Foretell {1}{U}".
#[test]
fn augury_raven_is_foretold_for_two_and_cast_for_one_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[AUGURY_RAVEN])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let lands = s.find_all_on_battlefield(P0, &ISLAND);
    let (s, raven) = foretold_next_turn(&s, &AUGURY_RAVEN, &lands[..2]);
    let s = resolve_top(&cast_from(&s, P0, raven, vec![], foretell_payment(&lands[..2])).unwrap());
    let raven = s.find_on_battlefield(P0, &AUGURY_RAVEN).unwrap();
    assert!(s.has_keyword(raven, Keyword::Flying));
}

/// Avalanche Caller: "{2}: Target snow land you control becomes a 4/4
/// Elemental creature with hexproof and haste until end of turn. It's still a
/// land."
#[test]
fn avalanche_caller_animates_a_snow_land() {
    let s = Scenario::new()
        .battlefield(P0, &[AVALANCHE_CALLER, SNOW_COVERED_FOREST, FOREST])
        .battlefield(P1, &[SNOW_COVERED_FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let caller = s.find_on_battlefield(P0, &AVALANCHE_CALLER).unwrap();
    let snow = s.find_on_battlefield(P0, &SNOW_COVERED_FOREST).unwrap();
    let plain = s.find_on_battlefield(P0, &FOREST).unwrap();
    let theirs = s.find_on_battlefield(P1, &SNOW_COVERED_FOREST).unwrap();
    let index = ability_index(&s, caller, "Target snow land");
    for bad in [plain, theirs] {
        assert!(
            activate(
                &s,
                P0,
                caller,
                index,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "a snow land you control"
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            caller,
            index,
            vec![Target::Object(snow)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = s.characteristics(snow).unwrap();
    assert!(c.is_creature() && c.is_land());
    assert!(c.has_subtype("Elemental"));
    assert_eq!((s.power(snow), s.toughness(snow)), (Some(4), Some(4)));
    assert!(s.has_keyword(snow, Keyword::Hexproof));
    assert!(s.has_keyword(snow, Keyword::Haste));
}

/// Behold the Multiverse: "Scry 2, then draw two cards."
#[test]
fn behold_the_multiverse_scries_then_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[BEHOLD_THE_MULTIVERSE])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEHOLD_THE_MULTIVERSE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(hand_has(&s, P0, &ISLAND));
}

/// Bind the Monster: "When this Aura enters, tap enchanted creature. It deals
/// damage to you equal to its power. Enchanted creature doesn't untap during
/// its controller's untap step."
#[test]
fn bind_the_monster_taps_hurts_you_and_keeps_it_tapped() {
    let s = Scenario::new()
        .hand(P0, &[BIND_THE_MONSTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BIND_THE_MONSTER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(s.player(P0).life, 16, "4 damage to you");
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(angel).unwrap().tapped, "doesn't untap");
}

/// Brinebarrow Intruder: "Flash. When this creature enters, target creature
/// an opponent controls gets -2/-0 until end of turn."
#[test]
fn brinebarrow_intruder_shrinks_an_opposing_creature() {
    let s = Scenario::new()
        .hand(P0, &[BRINEBARROW_INTRUDER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &BRINEBARROW_INTRUDER).unwrap();
    assert!(s.has_keyword(card, Keyword::Flash));
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRINEBARROW_INTRUDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        refused_targets(&s, vec![Target::Object(cub)]),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(s.power(angel), Some(2));
    assert_eq!(s.toughness(angel), Some(4));
}

/// Cyclone Summoner: "When this creature enters, if you cast it from your
/// hand, return all permanents to their owners' hands except for Giants,
/// Wizards, and lands."
#[test]
fn cyclone_summoner_returns_everything_but_giants_wizards_and_lands() {
    let s = Scenario::new()
        .hand(P0, &[CYCLONE_SUMMONER])
        .battlefield(P0, &[BEAR_CUB, SOL_RING, ISLAND, FROSTPYRE_ARCANIST])
        .battlefield(P1, &[SERRA_ANGEL, UNDERSEA_INVADER, FOREST])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CYCLONE_SUMMONER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(hand_has(&s, P0, &BEAR_CUB));
    assert!(hand_has(&s, P0, &SOL_RING));
    assert!(hand_has(&s, P1, &SERRA_ANGEL));
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some(), "lands stay");
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert!(
        s.find_on_battlefield(P0, &FROSTPYRE_ARCANIST).is_some(),
        "Giant Wizard"
    );
    assert!(
        s.find_on_battlefield(P1, &UNDERSEA_INVADER).is_some(),
        "Giant Rogue"
    );
    assert!(s.find_on_battlefield(P0, &CYCLONE_SUMMONER).is_some());
}

/// Depart the Realm: "Return target nonland permanent to its owner's hand.
/// Foretell {U}".
#[test]
fn depart_the_realm_bounces_a_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[DEPART_THE_REALM])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEPART_THE_REALM,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEPART_THE_REALM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(hand_has(&s, P1, &SERRA_ANGEL));
}

#[test]
fn depart_the_realm_is_foretold_for_one_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 3])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DEPART_THE_REALM])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let lands = s.find_all_on_battlefield(P0, &ISLAND);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let (s, spell) = foretold_next_turn(&s, &DEPART_THE_REALM, &lands[..2]);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(angel)],
            foretell_payment(&lands[2..]),
        )
        .unwrap(),
    );
    assert!(hand_has(&s, P1, &SERRA_ANGEL));
}

/// Draugr Thought-Thief: "When this creature enters, look at the top card of
/// target player's library. You may put that card into their graveyard."
#[test]
fn draugr_thought_thief_may_mill_a_players_top_card() {
    for mill in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[DRAUGR_THOUGHT_THIEF])
            .library(P1, &[SERRA_ANGEL, ISLAND])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DRAUGR_THOUGHT_THIEF,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = resolve_top(&s);
        let angel = s.player(P1).library[0];
        let s = choose(&s, P0, if mill { vec![angel] } else { vec![] });
        assert_eq!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), mill);
        assert_eq!(s.player(P1).library.len(), if mill { 1 } else { 2 });
    }
}

/// Frostpyre Arcanist: "This spell costs {1} less to cast if you control a
/// Giant or a Wizard. When this creature enters, search your library for an
/// instant or sorcery card with the same name as a card in your graveyard ..."
#[test]
fn frostpyre_arcanist_costs_one_less_with_a_giant_or_wizard() {
    let build = |bf: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[FROSTPYRE_ARCANIST])
            .battlefield(P0, bf)
            .mana(P0, ManaType::Blue, 4)
            .build()
    };
    let s = build(&[MISTWALKER]);
    assert!(try_cast(&s, P0, &FROSTPYRE_ARCANIST, vec![], Payment::from_pool()).is_ok());
    let s = build(&[BEAR_CUB]);
    assert!(
        try_cast(&s, P0, &FROSTPYRE_ARCANIST, vec![], Payment::from_pool()).is_err(),
        "a Bear is neither"
    );
}

#[test]
fn frostpyre_arcanist_fetches_a_spell_named_like_one_in_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[FROSTPYRE_ARCANIST])
        .graveyard(P0, &[OPT, BEAR_CUB])
        .library(P0, &[LIGHTNING_BOLT, OPT, BEAR_CUB])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FROSTPYRE_ARCANIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 1, "only Opt matches a graveyard name");
    let s = choose(&s, P0, candidates);
    assert!(hand_has(&s, P0, &OPT));
}

/// Glimpse the Cosmos.
#[test]
fn glimpse_the_cosmos_takes_one_of_three_and_bottoms_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[GLIMPSE_THE_COSMOS])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLIMPSE_THE_COSMOS,
        vec![],
        Payment::from_pool(),
    ));
    let cub = s.player(P0).library[1];
    let s = choose(&s, P0, vec![cub]);
    assert!(hand_has(&s, P0, &BEAR_CUB));
    let s = order_rest(&s);
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(s.find_in_graveyard(P0, &GLIMPSE_THE_COSMOS).is_some());
}

#[test]
fn glimpse_the_cosmos_is_cast_from_the_graveyard_for_u_with_a_giant_and_then_exiled() {
    let s = Scenario::new()
        .graveyard(P0, &[GLIMPSE_THE_COSMOS])
        .battlefield(P0, &[UNDERSEA_INVADER])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_graveyard(P0, &GLIMPSE_THE_COSMOS).unwrap();
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], alt).unwrap());
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    let s = order_rest(&s);
    exiled(&s, &GLIMPSE_THE_COSMOS);
    assert!(s.find_in_graveyard(P0, &GLIMPSE_THE_COSMOS).is_none());
}

#[test]
fn glimpse_the_cosmos_needs_a_giant_to_be_cast_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[GLIMPSE_THE_COSMOS])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_graveyard(P0, &GLIMPSE_THE_COSMOS).unwrap();
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, card, vec![], alt).is_err());
}

/// Littjara Kinseekers.
#[test]
fn littjara_kinseekers_grows_with_three_creatures_sharing_a_type() {
    for (bf, grows) in [
        (vec![BEAR_CUB, BEAR_CUB], true),
        (vec![BEAR_CUB, SERRA_ANGEL], false),
    ] {
        let s = Scenario::new()
            .hand(P0, &[LITTJARA_KINSEEKERS])
            .battlefield(P0, &bf)
            .library(P0, &[ISLAND, ISLAND])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LITTJARA_KINSEEKERS,
            vec![],
            Payment::from_pool(),
        ));
        let kin = s.find_on_battlefield(P0, &LITTJARA_KINSEEKERS).unwrap();
        assert!(s.has_keyword(kin, Keyword::Changeling));
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.power(kin), Some(if grows { 3 } else { 2 }));
        assert_eq!(s.pending.is_some(), grows, "scry 1 only with the counter");
    }
}

/// Mists of Littjara: "Flash. Enchant creature or Vehicle. Enchanted creature
/// gets -3/-0."
#[test]
fn mists_of_littjara_gives_minus_three_power() {
    let s = Scenario::new()
        .hand(P0, &[MISTS_OF_LITTJARA])
        .battlefield(P1, &[SERRA_ANGEL, SOL_RING])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let card = s.find_in_hand(P0, &MISTS_OF_LITTJARA).unwrap();
    assert!(s.has_keyword(card, Keyword::Flash));
    assert!(
        try_cast(
            &s,
            P0,
            &MISTS_OF_LITTJARA,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err(),
        "an artifact that isn't a Vehicle"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MISTS_OF_LITTJARA,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(4)));
}

/// Mistwalker: "Changeling. Flying. {1}{U}: +1/-1 until end of turn."
#[test]
fn mistwalker_pumps_power_for_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTWALKER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let walker = s.find_on_battlefield(P0, &MISTWALKER).unwrap();
    assert!(s.has_keyword(walker, Keyword::Flying));
    assert!(s.characteristics(walker).unwrap().has_subtype("Goblin"));
    let index = ability_index(&s, walker, "+1/-1");
    let s = resolve_top(&activate(&s, P0, walker, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(walker), s.toughness(walker)), (Some(2), Some(3)));
}

/// Orvar, the All-Form.
#[test]
fn orvar_copies_a_permanent_you_control_targeted_by_your_instant() {
    let s = Scenario::new()
        .battlefield(P0, &[ORVAR_THE_ALL_FORM, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // At an opponent's permanent: no trigger.
    let theirs = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert_eq!(theirs.stack.len(), 1);
    // At your own other permanent: a token copy of it.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        choose(&s, P0, vec![cub])
    } else {
        s
    };
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 2);
}

#[test]
fn orvar_copies_a_permanent_when_an_opponent_makes_you_discard_it() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[MIND_ROT])
        .hand(P0, &[ORVAR_THE_ALL_FORM, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P1, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        let orvar = s.find_in_hand(P0, &ORVAR_THE_ALL_FORM).unwrap();
        let island = s.find_in_hand(P0, &ISLAND).unwrap();
        choose(&s, P0, vec![orvar, island])
    } else {
        s
    };
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let copy = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(copy), Some(4));
}

/// Ravenform: "Exile target artifact or creature. Its controller creates a
/// 1/1 blue Bird creature token with flying. Foretell {U}"
#[test]
fn ravenform_exiles_and_gives_its_controller_a_bird() {
    let s = Scenario::new()
        .hand(P0, &[RAVENFORM])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RAVENFORM,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAVENFORM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    exiled(&s, &SERRA_ANGEL);
    let bird = s.find_on_battlefield_named(P1, "Bird Token").unwrap();
    assert!(s.has_keyword(bird, Keyword::Flying));
    assert!(s.find_on_battlefield_named(P0, "Bird Token").is_none());
}

#[test]
fn ravenform_hits_an_artifact_too() {
    let s = Scenario::new()
        .hand(P0, &[RAVENFORM])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAVENFORM,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    exiled(&s, &SOL_RING);
}

/// Reflections of Littjara: "As this enchantment enters, choose a creature
/// type. Whenever you cast a spell of the chosen type, copy that spell."
#[test]
fn reflections_of_littjara_copies_spells_of_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[REFLECTIONS_OF_LITTJARA, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REFLECTIONS_OF_LITTJARA,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Bear");
    // A spell of another type: no copy.
    let angel = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    assert_eq!(angel.stack.len(), 1);
    // A Bear spell: the trigger copies it, and the copy becomes a token.
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 2);
}

/// Run Ashore.
#[test]
fn run_ashore_can_do_both_modes() {
    let s = Scenario::new()
        .hand(P0, &[RUN_ASHORE])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &RUN_ASHORE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![0, 1])
            .targets(vec![Target::Object(angel), Target::Object(cub)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    // The owner chooses top or bottom (option 0 is the top).
    let s = if s.pending.is_some() {
        option(&s, P1, 0)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P1).library.len(), 4);
    assert!(hand_has(&s, P1, &BEAR_CUB));
}

#[test]
fn run_ashore_with_one_mode_returns_to_hand() {
    let s = Scenario::new()
        .hand(P0, &[RUN_ASHORE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &RUN_ASHORE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![1])
            .targets(vec![Target::Object(angel)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert!(hand_has(&s, P1, &SERRA_ANGEL));
}

/// Rune of Flight: "Enchant permanent. When this Aura enters, draw a card. As
/// long as enchanted permanent is a creature, it has flying. As long as
/// enchanted permanent is an Equipment, it has 'Equipped creature has
/// flying.'"
#[test]
fn rune_of_flight_draws_and_gives_a_creature_flying() {
    let s = Scenario::new()
        .hand(P0, &[RUNE_OF_FLIGHT])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUNE_OF_FLIGHT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.has_keyword(cub, Keyword::Flying));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn rune_of_flight_on_an_equipment_gives_the_equipped_creature_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GOLDVEIN_PICK])
        .attached(P0, &GOLDVEIN_PICK, P0, &BEAR_CUB)
        .attached(P0, &RUNE_OF_FLIGHT, P0, &GOLDVEIN_PICK)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(cub, Keyword::Flying), "equipped creature");
    assert!(!s.has_keyword(lions, Keyword::Flying));
}

/// Saw It Coming: "Counter target spell. Foretell {1}{U}"
#[test]
fn saw_it_coming_counters_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SERRA_ANGEL])
        .hand(P0, &[SAW_IT_COMING])
        .mana(P1, ManaType::White, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
    let angel = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAW_IT_COMING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Strategic Planning: "Look at the top three cards of your library. Put one
/// of them into your hand and the rest into your graveyard."
#[test]
fn strategic_planning_keeps_one_and_mills_two() {
    let s = Scenario::new()
        .hand(P0, &[STRATEGIC_PLANNING])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRATEGIC_PLANNING,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.player(P0).library[2];
    let s = choose(&s, P0, vec![angel]);
    assert!(hand_has(&s, P0, &SERRA_ANGEL));
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Undersea Invader: "Flash. This creature enters tapped."
#[test]
fn undersea_invader_has_flash_and_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[UNDERSEA_INVADER])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let card = s.find_in_hand(P0, &UNDERSEA_INVADER).unwrap();
    assert!(s.has_keyword(card, Keyword::Flash));
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNDERSEA_INVADER,
        vec![],
        Payment::from_pool(),
    ));
    let invader = s.find_on_battlefield(P0, &UNDERSEA_INVADER).unwrap();
    assert!(s.object(invader).unwrap().tapped);
}

/// Absorb Identity: "Return target creature to its owner's hand. You may have
/// Shapeshifters you control become copies of that creature until end of
/// turn."
#[test]
fn absorb_identity_bounces_and_may_copy_it_onto_shapeshifters() {
    for copy in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[ABSORB_IDENTITY])
            .battlefield(P0, &[MISTWALKER, BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let walker = s.find_on_battlefield(P0, &MISTWALKER).unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ABSORB_IDENTITY,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        let s = option(&s, P0, usize::from(copy));
        assert!(hand_has(&s, P1, &SERRA_ANGEL));
        let name = s.characteristics(walker).unwrap().name.clone();
        assert_eq!(name == "Serra Angel", copy);
        assert_eq!(
            s.characteristics(cub).unwrap().name,
            "Bear Cub",
            "not a Shapeshifter"
        );
    }
}

/// Giant's Grasp: "Enchant Giant you control. When this Aura enters, gain
/// control of target nonland permanent for as long as this Aura remains on
/// the battlefield."
#[test]
fn giants_grasp_steals_a_nonland_permanent_while_it_stays() {
    let s = Scenario::new()
        .hand(P0, &[GIANTS_GRASP, DEPART_THE_REALM])
        .battlefield(P0, &[UNDERSEA_INVADER, MIND_STONE])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let invader = s.find_on_battlefield(P0, &UNDERSEA_INVADER).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GIANTS_GRASP,
            vec![Target::Object(stone)],
            Payment::from_pool()
        )
        .is_err(),
        "enchant a Giant"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANTS_GRASP,
        vec![Target::Object(invader)],
        Payment::from_pool(),
    ));
    assert!(refused_targets(&s, vec![Target::Object(island)]), "nonland");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(s.object(angel).unwrap().controller, P0);
    // Bouncing the enchanted Giant sends the Aura away: control returns.
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEPART_THE_REALM,
        vec![Target::Object(invader)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().controller, P1);
}

/// Giant's Amulet: "When this Equipment enters, you may pay {3}{U}. If you
/// do, create a 4/4 blue Giant Wizard creature token, then attach this
/// Equipment to it. Equipped creature gets +0/+1 and has 'This creature has
/// hexproof as long as it's untapped.'"
#[test]
fn giants_amulet_may_pay_for_an_equipped_giant_wizard() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[GIANTS_AMULET])
            .mana(P0, ManaType::Blue, 5)
            .build();
        let s = resolve_top(&cast(&s, P0, &GIANTS_AMULET, vec![], Payment::from_pool()));
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P0,
            if pay_it {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        let giant = s.find_on_battlefield_named(P0, "Giant Wizard Token");
        assert_eq!(giant.is_some(), pay_it);
        if let Some(giant) = giant {
            assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(5)));
            assert!(s.has_keyword(giant, Keyword::Hexproof), "untapped");
            let amulet = s.find_on_battlefield(P0, &GIANTS_AMULET).unwrap();
            assert_eq!(s.object(amulet).unwrap().attached_to, Some(giant));
        }
    }
}

#[test]
fn giants_amulet_hexproof_ends_while_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .attached(P0, &GIANTS_AMULET, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(cub, Keyword::Hexproof));
    assert_eq!(s.toughness(cub), Some(3));
    assert!(!s.has_keyword(lions, Keyword::Hexproof));
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .attached(P0, &GIANTS_AMULET, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(cub, Keyword::Hexproof), "tapped");
}

/// Inga Rune-Eyes: "When Inga Rune-Eyes dies, draw three cards if three or
/// more creatures died this turn." Counted as the ability resolves, so the
/// creatures dying with Inga count, whichever is destroyed first.
#[test]
fn inga_rune_eyes_counts_creatures_dying_with_it() {
    for inga_first in [true, false] {
        let mut b = Scenario::new();
        if inga_first {
            b = b.battlefield(P0, &[INGA_RUNE_EYES, GRIZZLY_BEARS]);
        } else {
            b = b.battlefield(P0, &[GRIZZLY_BEARS, INGA_RUNE_EYES]);
        }
        let s = b
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[WRATH_OF_GOD])
            .library(P0, &[ISLAND; 5])
            .mana(P0, ManaType::White, 4)
            .build();
        let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
        assert_eq!(s.stack.len(), 1, "Inga's dies trigger");
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).hand.len(), 3, "three creatures died");
    }
    // Two creatures: no cards.
    let s = Scenario::new()
        .battlefield(P0, &[INGA_RUNE_EYES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[WRATH_OF_GOD])
        .library(P0, &[ISLAND; 5])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WRATH_OF_GOD,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.player(P0).hand.is_empty());
}

/// Surtland Elementalist.
#[test]
fn surtland_elementalist_costs_two_more_unless_you_reveal_a_giant() {
    let build = |hand: &[OracleId], blue: u32| {
        Scenario::new()
            .hand(P0, &[SURTLAND_ELEMENTALIST])
            .hand(P0, hand)
            .mana(P0, ManaType::Blue, blue)
            .build()
    };
    let pay = |extra: Vec<AdditionalCost>| Payment {
        additional: extra,
        ..Payment::from_pool()
    };
    // Paying {2}: nine mana in all.
    let s = build(&[], 9);
    assert!(
        try_cast(
            &s,
            P0,
            &SURTLAND_ELEMENTALIST,
            vec![],
            pay(vec![AdditionalCost::OneOf(1)])
        )
        .is_ok()
    );
    let s = build(&[], 8);
    assert!(
        try_cast(
            &s,
            P0,
            &SURTLAND_ELEMENTALIST,
            vec![],
            pay(vec![AdditionalCost::OneOf(1)])
        )
        .is_err()
    );
    // Revealing a Giant card from hand: seven mana.
    let s = build(&[UNDERSEA_INVADER, BEAR_CUB], 7);
    let invader = s.find_in_hand(P0, &UNDERSEA_INVADER).unwrap();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SURTLAND_ELEMENTALIST,
            vec![],
            pay(vec![AdditionalCost::OneOf(0), AdditionalCost::Reveal(cub)])
        )
        .is_err(),
        "not a Giant"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &SURTLAND_ELEMENTALIST,
            vec![],
            pay(vec![
                AdditionalCost::OneOf(0),
                AdditionalCost::Reveal(invader)
            ])
        )
        .is_ok()
    );
}

#[test]
fn surtland_elementalist_casts_an_instant_free_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[SURTLAND_ELEMENTALIST])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let elementalist = s.find_on_battlefield(P0, &SURTLAND_ELEMENTALIST).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = attack(&s, P0, &[elementalist], P1);
    let s = resolve_top(&s);
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Rule 716.3a: an Adventure is an instant or sorcery spell, though the card
/// is a creature card.
#[test]
fn surtland_elementalist_casts_an_adventure() {
    let s = Scenario::new()
        .battlefield(P0, &[SURTLAND_ELEMENTALIST])
        .hand(P0, &[BONECRUSHER_GIANT_STOMP])
        .step(Step::DeclareAttackers)
        .build();
    let id = s.find_on_battlefield(P0, &SURTLAND_ELEMENTALIST).unwrap();
    let giant = s.find_in_hand(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let s = resolve_top(&s);
    assert_eq!(castable_now(&s), [giant]);
    let free = Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, giant, vec![], free.clone()).is_err());
    let life = s.player(P1).life;
    let s = cast_adventure(&s, P0, giant, vec![Target::Player(P1)], free).unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, life - 2);
}

/// Icebreaker Kraken: affinity for snow lands; its enters trigger keeps the
/// opponent's artifacts and creatures from untapping in their next untap
/// step; returning three snow lands returns it to hand.
#[test]
fn icebreaker_kraken_freezes_and_returns() {
    let s = Scenario::new()
        .hand(P0, &[ICEBREAKER_KRAKEN])
        .battlefield(
            P0,
            &[
                SNOW_COVERED_FOREST,
                SNOW_COVERED_FOREST,
                SNOW_COVERED_FOREST,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 9)
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mut s = s;
    s.object_mut(bears).unwrap().tapped = true;
    // {10}{U}{U} less three: nine mana.
    let s = resolve_top(&cast(
        &s,
        P0,
        &ICEBREAKER_KRAKEN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");

    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ICEBREAKER_KRAKEN,
                SNOW_COVERED_FOREST,
                SNOW_COVERED_FOREST,
                SNOW_COVERED_FOREST,
            ],
        )
        .build();
    let kraken = s.find_on_battlefield(P0, &ICEBREAKER_KRAKEN).unwrap();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Snow-Covered Forest")
        .map(|o| o.id)
        .collect();
    let pay = Payment {
        additional: lands.iter().map(|id| AdditionalCost::Return(*id)).collect(),
        ..Payment::default()
    };
    let i = ability_index(&s, kraken, "Return three");
    let s = resolve_top(&activate(&s, P0, kraken, i, vec![], pay).unwrap());
    assert!(s.find_in_hand(P0, &ICEBREAKER_KRAKEN).is_some());
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// Alrund, God of the Cosmos: +1/+1 per card in hand; at your end step a
/// card type is chosen and the revealed cards of that type go to hand.
#[test]
fn alrund_chooses_a_card_type_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[ALRUND_GOD_OF_THE_COSMOS_HAKKA_WHISPERING_RAVEN])
        .hand(P0, &[ISLAND, ISLAND])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .build();
    let alrund = s
        .find_on_battlefield(P0, &ALRUND_GOD_OF_THE_COSMOS_HAKKA_WHISPERING_RAVEN)
        .unwrap();
    assert_eq!((s.power(alrund), s.toughness(alrund)), (Some(3), Some(3)));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let creature = CardType::ALL
        .iter()
        .position(|t| *t == CardType::Creature)
        .unwrap();
    let s = option(&s, P0, creature);
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// Frost Augur: {S}, {T}: a snow card on top may be taken; paid with snow
/// mana only.
#[test]
fn frost_augur_takes_a_snow_card() {
    let s = Scenario::new()
        .battlefield(P0, &[FROST_AUGUR, ISLAND, SNOW_COVERED_ISLAND])
        .library(P0, &[SNOW_COVERED_FOREST, ISLAND])
        .build();
    let augur = s.find_on_battlefield(P0, &FROST_AUGUR).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let snow = s.find_on_battlefield(P0, &SNOW_COVERED_ISLAND).unwrap();
    assert!(
        activate(&s, P0, augur, 0, vec![], Payment::tap(&[island])).is_err(),
        "{{S}} needs snow mana"
    );
    let s = resolve_top(&activate(&s, P0, augur, 0, vec![], Payment::tap(&[snow])).unwrap());
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_hand(P0, &SNOW_COVERED_FOREST).is_some());
}

/// Frostpeak Yeti: {1}{S}: can't be blocked this turn.
#[test]
fn frostpeak_yeti_becomes_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[FROSTPEAK_YETI, ISLAND, SNOW_COVERED_ISLAND])
        .build();
    let yeti = s.find_on_battlefield(P0, &FROSTPEAK_YETI).unwrap();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let s = resolve_top(&activate(&s, P0, yeti, 0, vec![], Payment::tap(&lands)).unwrap());
    assert!(
        s.continuous_effects
            .iter()
            .any(|e| e.affected.contains(&yeti))
    );
}

/// Icebind Pillar: {S}, {T}: tap target artifact or creature.
#[test]
fn icebind_pillar_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[ICEBIND_PILLAR, SNOW_COVERED_ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let pillar = s.find_on_battlefield(P0, &ICEBIND_PILLAR).unwrap();
    let snow = s.find_on_battlefield(P0, &SNOW_COVERED_ISLAND).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pillar,
            0,
            vec![Target::Object(bears)],
            Payment::tap(&[snow]),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

/// Pilfering Hawk: {S}, {T}: draw, then discard.
#[test]
fn pilfering_hawk_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[PILFERING_HAWK, SNOW_COVERED_ISLAND])
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST])
        .build();
    let hawk = s.find_on_battlefield(P0, &PILFERING_HAWK).unwrap();
    let snow = s.find_on_battlefield(P0, &SNOW_COVERED_ISLAND).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hawk,
            ability_index(&s, hawk, "Draw"),
            vec![],
            Payment::tap(&[snow]),
        )
        .unwrap(),
    );
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Ascendant Spirit: each step needs the one before; snow mana pays.
#[test]
fn ascendant_spirit_ascends() {
    let s = Scenario::new()
        .battlefield(P0, &[ASCENDANT_SPIRIT])
        .battlefield(P0, &[SNOW_COVERED_ISLAND; 9])
        .build();
    let spirit = s.find_on_battlefield(P0, &ASCENDANT_SPIRIT).unwrap();
    let mut lands: Vec<ObjectId> = s.find_all_on_battlefield(P0, &SNOW_COVERED_ISLAND);
    let mut take = |n: usize| lands.drain(..n).collect::<Vec<_>>();
    let warrior = ability_index(&s, spirit, "Spirit Warrior with");
    let angel = ability_index(&s, spirit, "If this creature is a Warrior");
    let draw = ability_index(&s, spirit, "If this creature is an Angel");
    let s =
        resolve_top(&activate(&s, P0, spirit, warrior, vec![], Payment::tap(&take(2))).unwrap());
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(2), Some(3)));
    let s = resolve_top(&activate(&s, P0, spirit, angel, vec![], Payment::tap(&take(3))).unwrap());
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(4), Some(4)));
    assert!(s.has_keyword(spirit, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, spirit, draw, vec![], Payment::tap(&take(4))).unwrap());
    assert_eq!(s.power(spirit), Some(6));
    let chars = s.characteristics_arc(spirit).unwrap();
    assert!(
        chars
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_)))
    );
}

/// Berg Strider: taps; with {S} spent it also keeps the permanent tapped
/// through its controller's next untap step.
#[test]
fn berg_strider_freezes_with_snow() {
    let s = Scenario::new()
        .hand(P0, &[BERG_STRIDER])
        .battlefield(P0, &[SNOW_COVERED_ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BERG_STRIDER, vec![], Payment::tap(&lands)));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(bears).unwrap().tapped, "snow was spent");
}

/// Graven Lore: scry X (the {S} spent), then draw three.
#[test]
fn graven_lore_scries_for_snow() {
    let s = Scenario::new()
        .hand(P0, &[GRAVEN_LORE])
        .battlefield(
            P0,
            &[
                SNOW_COVERED_ISLAND,
                SNOW_COVERED_ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .library(P0, &[ISLAND; 6])
        .build();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let s = resolve_top(&cast(&s, P0, &GRAVEN_LORE, vec![], Payment::tap(&lands)));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Scry { looked: cards, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected scry: {:?}", s.pending);
    };
    assert_eq!(cards.len(), 2);
}

/// Mystic Reflection: the next creature to enter this turn enters as a copy
/// of the chosen creature (as it last existed, if it has left); the one
/// after enters as itself.
#[test]
fn mystic_reflection_copies_the_next_creature() {
    let s = Scenario::new()
        .hand(P0, &[MYSTIC_REFLECTION, GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 4)
        .build();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYSTIC_REFLECTION,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let copy = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Craw Wurm")
        .expect("entered as a copy of Craw Wurm")
        .id;
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(6), Some(4)));
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "only the next time"
    );
}

// ---------------------------------------------------------------------------

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Glimpse the Cosmos: only a cast by its own graveyard permission exiles it;
/// cast from the graveyard under another permission it goes to the graveyard.
#[test]
fn glimpse_the_cosmos_cast_under_another_permission_goes_to_the_graveyard() {
    let permission =
        CardDefinition::enchantment(OracleId::new("test-permission"), "Test Permission", "{0}")
            .with_ability(Ability::Static(StaticAbility::MayPlay {
                exiled_instead_of_graveyard: false,
                filter: ObjectFilter::card_in_graveyard().you_own(),
                cast_only: true,
                free: false,
                once_per_type: false,
                condition: None,
                additional_costs: vec![],
                life_for_mana_value: false,
            }));
    let s = Scenario::new()
        .graveyard(P0, &[GLIMPSE_THE_COSMOS])
        .permanent(P0, permission)
        .battlefield(P0, &[UNDERSEA_INVADER])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_graveyard(P0, &GLIMPSE_THE_COSMOS).unwrap();
    // Paying its mana cost: not the {U} alternative cost.
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    let s = order_rest(&s);
    assert!(s.find_in_graveyard(P0, &GLIMPSE_THE_COSMOS).is_some());
    assert!(s.exile.is_empty());
}

/// Berg Strider without {S}: the permanent untaps normally.
#[test]
fn berg_strider_without_snow_lets_the_permanent_untap() {
    let s = Scenario::new()
        .hand(P0, &[BERG_STRIDER])
        .battlefield(P0, &[ISLAND; 5])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let lands = s.find_all_on_battlefield(P0, &ISLAND);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BERG_STRIDER, vec![], Payment::tap(&lands)));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!s.object(bears).unwrap().tapped, "no snow was spent");
}

/// Ascendant Spirit: the later steps do nothing unless it is already a
/// Warrior / an Angel; once an Angel its granted trigger draws.
#[test]
fn ascendant_spirit_steps_check_their_condition_and_the_trigger_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[ASCENDANT_SPIRIT])
        .battlefield(P0, &[SNOW_COVERED_ISLAND; 16])
        .unknown_library(P0, 3)
        .build();
    let spirit = s.find_on_battlefield(P0, &ASCENDANT_SPIRIT).unwrap();
    let mut lands: Vec<ObjectId> = s.find_all_on_battlefield(P0, &SNOW_COVERED_ISLAND);
    let mut take = |n: usize| lands.drain(..n).collect::<Vec<_>>();
    let warrior = ability_index(&s, spirit, "Spirit Warrior with");
    let angel = ability_index(&s, spirit, "If this creature is a Warrior");
    let draw = ability_index(&s, spirit, "If this creature is an Angel");
    // Not a Warrior yet: the 4/4 step does nothing.
    let s = resolve_top(&activate(&s, P0, spirit, angel, vec![], Payment::tap(&take(3))).unwrap());
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(1), Some(1)));
    assert!(!s.has_keyword(spirit, Keyword::Flying));
    // A Warrior but not an Angel: the last step does nothing.
    let s =
        resolve_top(&activate(&s, P0, spirit, warrior, vec![], Payment::tap(&take(2))).unwrap());
    let s = resolve_top(&activate(&s, P0, spirit, draw, vec![], Payment::tap(&take(4))).unwrap());
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(2), Some(3)));
    // Now ascend fully.
    let s = resolve_top(&activate(&s, P0, spirit, angel, vec![], Payment::tap(&take(3))).unwrap());
    let s = resolve_top(&activate(&s, P0, spirit, draw, vec![], Payment::tap(&take(4))).unwrap());
    assert_eq!(s.power(spirit), Some(6));
    // It deals combat damage to a player: draw a card.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[spirit], P1);
    let s = advance_until(&s, |s| {
        !s.stack.is_empty() || s.turn.step == Step::PostcombatMain
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).life, 14);
}

/// Frost Augur: a nonsnow top card isn't offered and stays on top.
#[test]
fn frost_augur_leaves_a_nonsnow_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[FROST_AUGUR, SNOW_COVERED_ISLAND])
        .library(P0, &[ISLAND, SNOW_COVERED_FOREST])
        .build();
    let augur = s.find_on_battlefield(P0, &FROST_AUGUR).unwrap();
    let snow = s.find_on_battlefield(P0, &SNOW_COVERED_ISLAND).unwrap();
    let s = resolve_top(&activate(&s, P0, augur, 0, vec![], Payment::tap(&[snow])).unwrap());
    assert!(s.pending.is_none(), "nothing to offer");
    assert!(s.player(P0).hand.is_empty());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Island");
}

/// Cyclone Summoner: put onto the battlefield without being cast from hand,
/// it returns nothing.
#[test]
fn cyclone_summoner_returns_nothing_unless_cast_from_hand() {
    let s = Scenario::new()
        .graveyard(P0, &[CYCLONE_SUMMONER])
        .hand(P0, &[ZOMBIFY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let summoner = s.find_in_graveyard(P0, &CYCLONE_SUMMONER).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ZOMBIFY,
        vec![Target::Object(summoner)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &CYCLONE_SUMMONER).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Mystic Reflection: the copy uses the chosen creature's last known values
/// if it left; it's used up only this turn.
#[test]
fn mystic_reflection_uses_last_known_values_and_ends_with_the_turn() {
    let s = Scenario::new()
        .hand(P0, &[MYSTIC_REFLECTION, GRIZZLY_BEARS, DOOM_BLADE])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MYSTIC_REFLECTION,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    // The chosen creature dies before anything enters.
    let s = settle(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &CRAW_WURM).is_none());
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let copy = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Craw Wurm")
        .expect("a copy of Craw Wurm as it last existed")
        .id;
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(6), Some(4)));

    // "This turn": a creature entering next turn is itself.
    let s = Scenario::new()
        .hand(P0, &[MYSTIC_REFLECTION, GRIZZLY_BEARS])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[CRAW_WURM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MYSTIC_REFLECTION,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.pending.is_none()
    });
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = settle(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::tap(&forests),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Orvar: a spell that targets only Orvar itself doesn't trigger it.
#[test]
fn orvar_ignores_a_spell_that_targets_only_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[ORVAR_THE_ALL_FORM])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let orvar = s.find_on_battlefield(P0, &ORVAR_THE_ALL_FORM).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(orvar)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "only the spell: no trigger");
}

// ---------------------------------------------------------------------------

/// Giant's Grasp: if the Aura leaves before its trigger resolves, you don't
/// gain control.
#[test]
fn giants_grasp_gains_no_control_if_it_leaves_before_the_trigger_resolves() {
    let s = Scenario::new()
        .hand(P0, &[GIANTS_GRASP, DEPART_THE_REALM])
        .battlefield(P0, &[UNDERSEA_INVADER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let invader = s.find_on_battlefield(P0, &UNDERSEA_INVADER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANTS_GRASP,
        vec![Target::Object(invader)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    // The trigger is on the stack: bounce the Aura's Giant in response.
    let s = cast(
        &s,
        P0,
        &DEPART_THE_REALM,
        vec![Target::Object(invader)],
        Payment::from_pool(),
    );
    let mut s = s;
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.object(angel).unwrap().controller, P1);
}

// ----- Cosima, God of the Voyage // The Omenkeel --------------------------

/// P0's next main phase with priority and nothing pending.
fn cosima_to_my_main(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::PrecombatMain
            && s.turn.active_player == P0
            && s.priority == Some(P0)
            && s.stack.is_empty()
            && s.pending.is_none()
    })
}

fn cosima_in_exile(s: &GameState) -> Option<ObjectId> {
    s.exile.iter().copied().find(|id| {
        s.object(*id).unwrap().card.oracle_id.as_ref()
            == Some(&COSIMA_GOD_OF_THE_VOYAGE_THE_OMENKEEL)
    })
}

fn cosima_position() -> Scenario {
    Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[COSIMA_GOD_OF_THE_VOYAGE_THE_OMENKEEL])
        .hand(P0, &[FOREST, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

/// Runs to P0's upkeep and answers Cosima's "you may exile Cosima".
fn cosima_upkeep(exile: bool) -> GameState {
    let s = advance_until(&cosima_position().build(), |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && s.priority.is_some()
    });
    option(&resolve_top(&s), P0, usize::from(exile))
}

/// Cosima: "you may exile Cosima" at your upkeep; declining keeps it.
#[test]
fn cosima_may_stay_on_the_battlefield() {
    let s = cosima_upkeep(false);
    assert!(
        s.find_on_battlefield(P0, &COSIMA_GOD_OF_THE_VOYAGE_THE_OMENKEEL)
            .is_some()
    );
    assert!(cosima_in_exile(&s).is_none());
}

/// Cosima's granted ability works from exile (rule 113.6b): each land you
/// control entering lets you put a voyage counter on it; when you don't,
/// it returns with X +1/+1 counters and you draw X, X its voyage counters.
#[test]
fn cosima_voyages_from_exile_and_returns_with_counters() {
    let s = cosima_upkeep(true);
    assert!(cosima_in_exile(&s).is_some(), "exiled");
    let s = cosima_to_my_main(&s);
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.stack.len(), 1, "the exiled Cosima's ability triggered");
    let s = option(&resolve_top(&s), P0, 0);
    let cosima = cosima_in_exile(&s).expect("still exiled");
    assert_eq!(
        s.object(cosima)
            .unwrap()
            .counters
            .get(&CounterKind::Named("voyage".into()))
            .copied(),
        Some(1)
    );
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = cosima_to_my_main(&s);
    let hand = s.player(P0).hand.len();
    let s = play_land(&s, P0, &FOREST);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(cosima_in_exile(&s).is_none());
    let back = s
        .find_on_battlefield(P0, &COSIMA_GOD_OF_THE_VOYAGE_THE_OMENKEEL)
        .expect("returned");
    assert_eq!(
        s.object(back)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied(),
        Some(1)
    );
    assert_eq!(s.player(P0).hand.len(), hand, "played a land, drew 1");
}

/// The Omenkeel: crewed, its combat damage to a player exiles that many
/// cards from the top of their library, and you may play the lands among
/// them while they remain exiled.
#[test]
fn the_omenkeel_exiles_cards_and_lets_you_play_the_lands() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[COSIMA_GOD_OF_THE_VOYAGE_THE_OMENKEEL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST, GRIZZLY_BEARS, ISLAND, HILL_GIANT])
        .build();
    let keel = s
        .find_on_battlefield(P0, &COSIMA_GOD_OF_THE_VOYAGE_THE_OMENKEEL)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let crew_index = ability_index(&s, keel, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            keel,
            crew_index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[keel], P1);
    let s = advance_until(&s, |s| s.stack.len() == 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.exile.len(), 3, "the top three cards");
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    let theirs: Vec<ObjectId> = s.exile.clone();
    let land = *theirs
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .expect("Forest exiled");
    let bear_card = *theirs
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(&GRIZZLY_BEARS))
        .unwrap();
    assert!(!queries::can_cast(&s, bear_card, false, None), "only lands");
    let s = act(&s, GameAction::play_land(P0, land).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}
