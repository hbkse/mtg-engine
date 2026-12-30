//! Assorted general rules: doubling mana (701.10f), exchanges (701.12),
//! searching (701.23d), equip qualities (702.6c-d), protection from each
//! color (702.16h), "can't" effects (614.17b/d, 119.7-8), copy exceptions
//! (707.9e-f), drawing then acting on the drawn card (614.11b), and
//! kicker-only targets (702.33g).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// Rule 701.10f.
#[test]
fn doubling_cube_doubles_each_type() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_CUBE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let cube = s.find_on_battlefield(P0, &DOUBLING_CUBE).unwrap();
    let s = activate(&s, P0, cube, 0, vec![], Payment::from_pool()).unwrap();
    // {3} paid from the Colorless; then R R U doubled.
    let pool = &s.player(P0).mana_pool;
    assert_eq!((pool.get(ManaType::Red), pool.get(ManaType::Blue)), (4, 2));
}

/// Rules 701.12a / 701.12c: exchanging life totals.
#[test]
fn magus_of_the_mirror_exchanges_life_totals() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .life(P0, 5)
        .battlefield(P0, &[MAGUS_OF_THE_MIRROR])
        .build();
    let magus = s.find_on_battlefield(P0, &MAGUS_OF_THE_MIRROR).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            magus,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 5));
}

/// Rule 701.12c: a player whose life total can't change isn't given a new
/// one, so nothing is exchanged; 614.17b: nor can they pay life.
#[test]
fn platinum_emperion_stops_the_exchange_and_life_payments() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .life(P0, 5)
        .battlefield(
            P0,
            &[MAGUS_OF_THE_MIRROR, PLATINUM_EMPERION, YAWGMOTHS_BARGAIN],
        )
        .build();
    let magus = s.find_on_battlefield(P0, &MAGUS_OF_THE_MIRROR).unwrap();
    let bargain = s.find_on_battlefield(P0, &YAWGMOTHS_BARGAIN).unwrap();
    let err = activate(&s, P0, bargain, 1, vec![], Payment::from_pool()).unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            magus,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.player(P0).life, s.player(P1).life), (5, 20));
}

/// Rules 701.12d / 701.12f: exchanging graveyard and library works even
/// with an empty zone.
#[test]
fn morality_shift_exchanges_graveyard_and_library() {
    let s = Scenario::new()
        .hand(P0, &[MORALITY_SHIFT])
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &MORALITY_SHIFT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).library.len(), 2);
    // The empty library went to the graveyard, then Morality Shift itself.
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Rules 701.12d / 701.12f: "exchange your hand and graveyard": the cards
/// trade zones at once (a card going one way doesn't come back).
#[test]
fn exchanging_hand_and_graveyard() {
    let exchange = CardDefinition::sorcery(OracleId::new("test-exchange"), "Test Exchange", "{0}")
        .spell(
            vec![],
            Effect::exchange_zones(
                PlayerRef::Controller,
                FilterZone::Hand,
                FilterZone::Graveyard,
            ),
        );
    let s = Scenario::new()
        .card_in_hand(P0, exchange)
        .hand(P0, &[FOREST, ISLAND])
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Test Exchange").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    // And the spell itself, after resolving.
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// A saved "exchange your graveyard and library" loads as the same
/// exchange of zones.
#[test]
fn exchange_graveyard_and_library_saved_before_zones_loads() {
    let old = serde_json::json!({ "ExchangeGraveyardAndLibrary": { "player": "Controller" } });
    let loaded: Effect = serde_json::from_value(old).unwrap();
    assert_eq!(
        loaded,
        Effect::exchange_zones(
            PlayerRef::Controller,
            FilterZone::Graveyard,
            FilterZone::Library
        )
    );
}

/// Rule 701.23d: searching for "a card" must find one if there is one.
#[test]
fn demonic_tutor_must_find_a_card() {
    let s = Scenario::new()
        .hand(P0, &[DEMONIC_TUTOR])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DEMONIC_TUTOR, vec![], Payment::from_pool()));
    let err = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![],
        },
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");
    let swamp = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Swamp")
        .unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

/// Rules 702.6c-d: "Equip legendary creature {3}" only targets legendary
/// creatures; "Equip {7}" any creature you control.
#[test]
fn blackblade_equip_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACKBLADE_REFORGED, BEAR_CUB, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let blade = s.find_on_battlefield(P0, &BLACKBLADE_REFORGED).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let err = activate(
        &s,
        P0,
        blade,
        1,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalTarget { .. }), "{err}");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            blade,
            2,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(cub), Some(4), "+1/+1 for each of two lands");
}

/// Rule 702.16h: protection from each color: colored sources can't target
/// or damage it; colorless ones can.
#[test]
fn protection_from_each_color() {
    let s = Scenario::new()
        .battlefield(P1, &[IRIDESCENT_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &IRIDESCENT_ANGEL).unwrap();
    let err = try_cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::IllegalTarget { .. }), "{err}");
}

/// Rule 614.17d: creature cards in graveyards can't enter the battlefield
/// (so persist can't return Kitchen Finks), and spells can't be cast from
/// graveyards.
#[test]
fn grafdiggers_cage() {
    let s = Scenario::new()
        .battlefield(P1, &[GRAFDIGGERS_CAGE])
        .battlefield(P0, &[KITCHEN_FINKS])
        .hand(P0, &[WRATH_OF_GOD])
        .graveyard(P0, &[TREASURE_CRUISE])
        .mana(P0, ManaType::White, 4)
        .build();
    let mut s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(s.find_in_graveyard(P0, &KITCHEN_FINKS).is_some());
    assert!(s.find_on_battlefield(P0, &KITCHEN_FINKS).is_none());
}

/// Rules 707.9b / 707.9e-f: Spark Double copies a legendary creature but
/// isn't legendary, and enters with an extra +1/+1 counter as a creature.
#[test]
fn spark_double_copy_exceptions() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACKBLADE_REFORGED, THALIA_GUARDIAN_OF_THRABEN])
        .hand(P0, &[SPARK_DOUBLE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let thalia = s
        .find_on_battlefield(P0, &THALIA_GUARDIAN_OF_THRABEN)
        .unwrap();
    let s = resolve_top(&cast(&s, P0, &SPARK_DOUBLE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![thalia]);
    let copy = s
        .permanents()
        .find(|o| o.card.name == "Thalia, Guardian of Thraben" && o.id != thalia)
        .expect("a copy")
        .id;
    let c = s.characteristics(copy).unwrap();
    assert!(!c.is_legendary());
    assert_eq!(s.power(copy), Some(3));
    assert!(s.object(thalia).is_some(), "no legend rule");
}

/// Rules 707.9f / 614.12: what the copy is as it enters, its own static
/// abilities applied, says which exceptions it gets: Gideon Blackblade is a
/// creature on your turn, so Spark Double copying it then has both the
/// loyalty counter and the +1/+1 counter (its ruling), and on another
/// player's turn only the loyalty counter.
#[test]
fn a_copy_exception_looks_at_the_copy_as_it_would_enter() {
    let enter = |active: PlayerId| {
        let mut s = Scenario::new()
            .battlefield(P0, &[GIDEON_BLACKBLADE, LEYLINE_OF_ANTICIPATION])
            .hand(P0, &[SPARK_DOUBLE])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let gideon = s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).unwrap();
        s.turn.active_player = active;
        let s = resolve_top(&cast(&s, P0, &SPARK_DOUBLE, vec![], Payment::from_pool()));
        let s = choose(&s, P0, vec![gideon]);
        let copy = *s.battlefield.last().unwrap();
        let counters = &s.object(copy).unwrap().counters;
        let of = |kind| counters.get(&kind).copied().unwrap_or(0);
        (of(CounterKind::Loyalty), of(CounterKind::PlusOnePlusOne))
    };
    assert_eq!(enter(P0), (5, 1));
    assert_eq!(enter(P1), (5, 0));
}

/// Rule 707.9f: so does an ability it gains only if it's a creature.
#[test]
fn an_ability_a_copy_gains_only_as_a_creature_looks_at_it_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_BLACKBLADE])
        .hand(P0, &[MORITTE_OF_THE_FROST])
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Green, 1)
        .build();
    let gideon = s.find_on_battlefield(P0, &GIDEON_BLACKBLADE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MORITTE_OF_THE_FROST,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![gideon]);
    let copy = *s.battlefield.last().unwrap();
    assert!(s.has_keyword(copy, Keyword::Changeling));
    let counters = &s.object(copy).unwrap().counters;
    assert_eq!(counters.get(&CounterKind::PlusOnePlusOne), Some(&2));
}

/// Rules 614.5 / 614.16: the counters a copy effect adds and those the
/// copied abilities have it enter with are put on it at once, so "that many
/// plus one" adds one, not two.
#[test]
fn a_copy_effects_counters_are_put_on_it_with_its_others() {
    let mut s = Scenario::new()
        .battlefield(P0, &[SERVANT_OF_THE_SCALE, HARDENED_SCALES])
        .hand(P0, &[SPARK_DOUBLE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let servant = s.find_on_battlefield(P0, &SERVANT_OF_THE_SCALE).unwrap();
    s.object_mut(servant)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    let s = resolve_top(&cast(&s, P0, &SPARK_DOUBLE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![servant]);
    let copy = *s.battlefield.last().unwrap();
    assert_eq!(s.power(copy), Some(3));
}

/// Rule 707.9e: when what it copied has it enter as a copy again, the first
/// copy effect's additional counter isn't put on it.
#[test]
fn a_copy_effects_counters_are_lost_to_the_next_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORIOUS_ANTHEM, CLONE, RUNECLAW_BEAR])
        .hand(P0, &[SPARK_DOUBLE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let clone = s.find_on_battlefield(P0, &CLONE).unwrap();
    let bear = s.find_on_battlefield(P0, &RUNECLAW_BEAR).unwrap();
    let s = resolve_top(&cast(&s, P0, &SPARK_DOUBLE, vec![], Payment::from_pool()));
    let entered = choose(&s, P0, vec![clone]);
    let s = choose(&entered, P0, vec![bear]);
    let copy = *s.battlefield.last().unwrap();
    assert_eq!(s.object(copy).unwrap().card.name, "Runeclaw Bear");
    assert!(s.object(copy).unwrap().counters.is_empty());
    // Declining the second, it's a Clone with the counter.
    let s = choose(&entered, P0, vec![]);
    let copy = *s.battlefield.last().unwrap();
    assert_eq!(s.object(copy).unwrap().card.name, "Clone");
    assert_eq!(s.power(copy), Some(2));
}

/// Rule 707.9e: nor does it enter tapped because the first copy effect says
/// so.
#[test]
fn entering_tapped_as_a_copy_is_lost_to_the_next_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[GLORIOUS_ANTHEM, CLONE, RUNECLAW_BEAR])
        .hand(P0, &[CALLIDUS_ASSASSIN])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Black, 1)
        .build();
    let clone = s.find_on_battlefield(P0, &CLONE).unwrap();
    let bear = s.find_on_battlefield(P0, &RUNECLAW_BEAR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALLIDUS_ASSASSIN,
        vec![],
        Payment::from_pool(),
    ));
    let entered = choose(&s, P0, vec![clone]);
    let tapped = |s: &GameState| s.object(*s.battlefield.last().unwrap()).unwrap().tapped;
    assert!(!tapped(&choose(&entered, P0, vec![bear])));
    assert!(tapped(&choose(&entered, P0, vec![])));
    assert!(tapped(&choose(&s, P0, vec![bear])));
}

/// Rules 205.3d / 208.3: a copy effect's creature types, power and
/// toughness are nothing to a copy that isn't a creature, even once another
/// effect makes it one.
#[test]
fn a_copy_that_isnt_a_creature_gains_no_creature_type_or_size() {
    for card in [GLASSPOOL_MIMIC_GLASSPOOL_SHORE, QUICKSILVER_GARGANTUAN] {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[TREETOP_VILLAGE])
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let village = s.find_on_battlefield(P0, &TREETOP_VILLAGE).unwrap();
        let animate = ability_index(&s, village, "becomes");
        let animated = |s: &GameState, id| {
            resolve_top(&activate(s, P0, id, animate, vec![], Payment::from_pool()).unwrap())
        };
        let s = animated(&s, village);
        let s = resolve_top(&cast(&s, P0, &card, vec![], Payment::from_pool()));
        let s = choose(&s, P0, vec![village]);
        let copy = *s.battlefield.last().unwrap();
        let c = s.characteristics(copy).unwrap();
        assert_eq!((c.power, c.toughness), (None, None));
        let s = animated(&s, copy);
        assert!(s.is_creature(copy));
        assert!(!s.characteristics(copy).unwrap().has_subtype("Rogue"));
        assert_eq!((s.power(copy), s.toughness(copy)), (Some(3), Some(3)));
    }
}

/// Rules 303.4f / 303.4g: a card put onto the battlefield "attached to that
/// creature" that enters as a copy of an Aura enchants that creature, with
/// nothing to choose, and stays where it was if it can't.
#[test]
fn a_copy_of_an_aura_put_onto_the_battlefield_attached_enchants_that_creature() {
    for protected in [false, true] {
        let mut host =
            CardDefinition::creature(OracleId::new("host"), "Host", "{0}", &["Bear"], 2, 2);
        if protected {
            let white = ObjectFilter::in_zone(FilterZone::Any).color(Color::White);
            host = host.with_ability(Ability::ProtectionFrom(white));
        }
        let raise = CardDefinition::sorcery(OracleId::new("raise"), "Raise", "{0}").spell(
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard()),
                TargetSpec::creature(),
            ],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: true,
                under: None,
                attached_to: Some(Objects::Target(1)),
                tapped: false,
                counters: vec![],
            },
        );
        let s = plenty(Scenario::new(), P0)
            .permanent(P0, host)
            .battlefield(P0, &[RUNECLAW_BEAR])
            .graveyard(P0, &[COPY_ENCHANTMENT])
            .hand(P0, &[PACIFISM])
            .card_in_hand(P0, raise)
            .build();
        let host = s.find_on_battlefield_named(P0, "Host").unwrap();
        let bear = s.find_on_battlefield(P0, &RUNECLAW_BEAR).unwrap();
        let copier = s.find_in_graveyard(P0, &COPY_ENCHANTMENT).unwrap();
        let target = vec![Target::Object(bear)];
        let s = resolve_top(&cast(&s, P0, &PACIFISM, target, Payment::from_pool()));
        let pacifism = *s.battlefield.last().unwrap();
        let raise = s.find_in_hand_named(P0, "Raise").unwrap();
        let targets = vec![Target::Object(copier), Target::Object(host)];
        let s = resolve_top(&cast_from(&s, P0, raise, targets, Payment::default()).unwrap());
        let s = choose(&s, P0, vec![pacifism]);
        assert!(s.pending.is_none(), "{:?}", s.pending);
        if protected {
            assert!(s.find_in_graveyard(P0, &COPY_ENCHANTMENT).is_some());
        } else {
            let copy = *s.battlefield.last().unwrap();
            assert_eq!(s.object(copy).unwrap().card.name, "Pacifism");
            assert_eq!(s.object(copy).unwrap().attached_to, Some(host));
        }
    }
}

/// Rule 614.11b-style "draw a card and reveal it": the drawn card is
/// discarded if it isn't a land.
#[test]
fn sindbad_discards_a_drawn_nonland() {
    let s = Scenario::new()
        .battlefield(P0, &[SINDBAD])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let sindbad = s.find_on_battlefield(P0, &SINDBAD).unwrap();
    let s = resolve_top(&activate(&s, P0, sindbad, 0, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Rules 702.33g / 601.2c: the creature target is chosen only if kicked.
#[test]
fn orims_thunder_kicker_only_target() {
    let base = Scenario::new()
        .battlefield(P1, &[DOUBLING_CUBE, SIEGE_WURM])
        .hand(P0, &[ORIMS_THUNDER])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cube = base.find_on_battlefield(P1, &DOUBLING_CUBE).unwrap();
    let wurm = base.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    // Unkicked: one target only.
    let err = try_cast(
        &base,
        P0,
        &ORIMS_THUNDER,
        vec![Target::Object(cube), Target::Object(wurm)],
        Payment::from_pool(),
    )
    .unwrap_err();
    assert!(!matches!(err, InvalidAction::NoPriority { .. }), "{err}");
    let s = resolve_top(&cast(
        &base,
        P0,
        &ORIMS_THUNDER,
        vec![Target::Object(cube)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &DOUBLING_CUBE).is_some());
    // Kicked: 2 damage (the Cube's mana value) to the Wurm.
    let thunder = base.find_in_hand(P0, &ORIMS_THUNDER).unwrap();
    let s = cast_from(
        &base,
        P0,
        thunder,
        vec![Target::Object(cube), Target::Object(wurm)],
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 1 }],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(wurm).unwrap().damage, 2);
}
