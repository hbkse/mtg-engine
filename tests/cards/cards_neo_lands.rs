//! Kamigawa: Neon Dynasty, lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A legendary 1/1 for the channel lands' cost reduction.
fn legend(n: u32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("neo-test-legend-{n}")),
        &format!("Legend {n}"),
        "{1}",
        &["Human"],
        1,
        1,
    )
    .legendary()
}

/// Taps a land for its first ability and returns what's in the pool.
fn tap_first(s: &GameState, land: ObjectId) -> GameState {
    activate(s, P0, land, 0, vec![], Payment::default()).unwrap()
}

/// Activates the channel ability of the land in P0's hand with `payment`
/// from the pool.
fn channel(
    s: &GameState,
    land: &OracleId,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, land).unwrap();
    let i = ability_index(s, card, "Channel");
    activate(s, P0, card, i, targets, Payment::from_pool())
}

// ----- Boseiju, Who Endures -----------------------------------------------------

/// Boseiju: {T}: Add {G}.
#[test]
fn boseiju_taps_for_green() {
    let s = Scenario::new()
        .battlefield(P0, &[BOSEIJU_WHO_ENDURES])
        .build();
    let land = s.find_on_battlefield(P0, &BOSEIJU_WHO_ENDURES).unwrap();
    let s = tap_first(&s, land);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Boseiju, channel: destroys an artifact, an enchantment or a nonbasic
/// land an opponent controls; its controller may then fetch a land with a
/// basic land type onto the battlefield.
#[test]
fn boseiju_channel_destroys_and_the_owner_may_search() {
    for target in [ORNITHOPTER, SPIRITED_COMPANION, MECH_HANGAR] {
        let s = Scenario::new()
            .hand(P0, &[BOSEIJU_WHO_ENDURES])
            .battlefield(P1, std::slice::from_ref(&target))
            .library(P1, &[MECH_HANGAR, PLAINS])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let victim = s.find_on_battlefield(P1, &target).unwrap();
        let s =
            resolve_top(&channel(&s, &BOSEIJU_WHO_ENDURES, vec![Target::Object(victim)]).unwrap());
        assert!(s.find_in_graveyard(P0, &BOSEIJU_WHO_ENDURES).is_some());
        assert!(s.find_on_battlefield(P1, &target).is_none(), "{target:?}");
        // The opponent decides whether to search.
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice { player: P1, .. })
        ));
        let s = option(&s, P1, 1);
        let plains = find_in_library(&s, P1, &PLAINS).unwrap();
        let hangar = find_in_library(&s, P1, &MECH_HANGAR).unwrap();
        // A land without a basic land type isn't a choice.
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P1,
                    objects: vec![hangar],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let s = choose(&s, P1, vec![plains]);
        assert!(s.find_on_battlefield(P1, &PLAINS).is_some());
    }
}

/// Boseiju, channel: the opponent may decline to search.
#[test]
fn boseiju_channel_search_is_optional() {
    let s = Scenario::new()
        .hand(P0, &[BOSEIJU_WHO_ENDURES])
        .battlefield(P1, &[ORNITHOPTER])
        .library(P1, &[PLAINS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let victim = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = resolve_top(&channel(&s, &BOSEIJU_WHO_ENDURES, vec![Target::Object(victim)]).unwrap());
    let s = option(&s, P1, 0);
    assert!(s.find_on_battlefield(P1, &PLAINS).is_none());
    assert!(find_in_library(&s, P1, &PLAINS).is_some());
}

/// Boseiju, channel: not a basic land, nor your own artifact; each legendary
/// creature you control makes it cost {1} less.
#[test]
fn boseiju_channel_refuses_basic_lands_and_costs_less_for_legends() {
    let s = Scenario::new()
        .hand(P0, &[BOSEIJU_WHO_ENDURES])
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[PLAINS])
        .permanent(P0, legend(1))
        .mana(P0, ManaType::Green, 1)
        .build();
    let basic = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let mine = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    for bad in [basic, mine] {
        assert!(channel(&s, &BOSEIJU_WHO_ENDURES, vec![Target::Object(bad)]).is_err());
    }
    // One legendary creature: {G} is enough.
    let s = Scenario::new()
        .hand(P0, &[BOSEIJU_WHO_ENDURES])
        .battlefield(P1, &[ORNITHOPTER])
        .permanent(P0, legend(1))
        .mana(P0, ManaType::Green, 1)
        .build();
    let victim = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    assert!(channel(&s, &BOSEIJU_WHO_ENDURES, vec![Target::Object(victim)]).is_ok());
    // None: {1}{G} is needed.
    let s = Scenario::new()
        .hand(P0, &[BOSEIJU_WHO_ENDURES])
        .battlefield(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Green, 1)
        .build();
    let victim = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    assert!(channel(&s, &BOSEIJU_WHO_ENDURES, vec![Target::Object(victim)]).is_err());
}

// ----- Eiganjo, Seat of the Empire ----------------------------------------------

/// Eiganjo: {T}: Add {W}.
#[test]
fn eiganjo_taps_for_white() {
    let s = Scenario::new()
        .battlefield(P0, &[EIGANJO_SEAT_OF_THE_EMPIRE])
        .build();
    let land = s
        .find_on_battlefield(P0, &EIGANJO_SEAT_OF_THE_EMPIRE)
        .unwrap();
    let s = tap_first(&s, land);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

/// Eiganjo, channel: 4 damage to an attacking or blocking creature, and
/// only to one; it costs {1} less for each legendary creature you control.
#[test]
fn eiganjo_channel_hits_an_attacking_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[EIGANJO_SEAT_OF_THE_EMPIRE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(P0, legend(1))
        .permanent(P0, legend(2))
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(channel(&s, &EIGANJO_SEAT_OF_THE_EMPIRE, vec![Target::Object(angel)]).is_err());
    // Two legendary creatures: {W} alone pays.
    let s =
        resolve_top(&channel(&s, &EIGANJO_SEAT_OF_THE_EMPIRE, vec![Target::Object(bear)]).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(
        s.find_in_graveyard(P0, &EIGANJO_SEAT_OF_THE_EMPIRE)
            .is_some()
    );
}

/// Eiganjo, channel: without a legendary creature it costs {2}{W}.
#[test]
fn eiganjo_channel_costs_three_without_legends() {
    let build = |mana: u32| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .hand(P0, &[EIGANJO_SEAT_OF_THE_EMPIRE])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    let s = build(1);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(channel(&s, &EIGANJO_SEAT_OF_THE_EMPIRE, vec![Target::Object(bear)]).is_err());
    let s = build(2);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    assert!(channel(&s, &EIGANJO_SEAT_OF_THE_EMPIRE, vec![Target::Object(bear)]).is_ok());
}

// ----- Mech Hangar --------------------------------------------------------------

/// Mech Hangar: {T}: Add {C}.
#[test]
fn mech_hangar_taps_for_colorless() {
    let s = Scenario::new().battlefield(P0, &[MECH_HANGAR]).build();
    let land = s.find_on_battlefield(P0, &MECH_HANGAR).unwrap();
    let s = tap_first(&s, land);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Mech Hangar: its any-color mana casts Pilot and Vehicle spells only.
#[test]
fn mech_hangar_mana_is_for_pilots_and_vehicles() {
    let s = Scenario::new()
        .battlefield(P0, &[MECH_HANGAR])
        .hand(P0, &[HOTSHOT_MECHANIC, SAVANNAH_LIONS])
        .build();
    let land = s.find_on_battlefield(P0, &MECH_HANGAR).unwrap();
    let s = activate_for_mana(&s, P0, land, 1, Payment::default(), ManaType::White).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    // Savannah Lions ({W}) isn't a Pilot or a Vehicle.
    assert!(
        try_cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_err(),
        "restricted mana can't cast a non-Pilot"
    );
    // Hotshot Mechanic is a Fox Pilot.
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOTSHOT_MECHANIC,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HOTSHOT_MECHANIC).is_some());
}

/// Mech Hangar: Vehicle spells too ({2}{W} Dragonfly Suit, from three).
#[test]
fn mech_hangar_mana_casts_a_vehicle() {
    let mut b = Scenario::new().hand(P0, &[DRAGONFLY_SUIT]);
    for _ in 0..3 {
        b = b.battlefield(P0, &[MECH_HANGAR]);
    }
    let s = b.build();
    let mut s = s;
    for land in s.find_all_on_battlefield(P0, &MECH_HANGAR) {
        s = activate_for_mana(&s, P0, land, 1, Payment::default(), ManaType::White).unwrap();
    }
    let s = resolve_top(&cast(&s, P0, &DRAGONFLY_SUIT, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &DRAGONFLY_SUIT).is_some());
}

/// Mech Hangar: {3}, {T}: target Vehicle becomes an artifact creature until
/// end of turn (not a non-Vehicle).
#[test]
fn mech_hangar_animates_a_vehicle() {
    let s = Scenario::new()
        .battlefield(P0, &[MECH_HANGAR, DRAGONFLY_SUIT, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let hangar = s.find_on_battlefield(P0, &MECH_HANGAR).unwrap();
    let suit = s.find_on_battlefield(P0, &DRAGONFLY_SUIT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.is_creature(suit));
    let i = ability_index(&s, hangar, "becomes an artifact creature");
    assert!(
        activate(
            &s,
            P0,
            hangar,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hangar,
            i,
            vec![Target::Object(suit)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.is_creature(suit));
}

// ----- Otawara, Soaring City ----------------------------------------------------

/// Otawara: {T}: Add {U}.
#[test]
fn otawara_taps_for_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[OTAWARA_SOARING_CITY])
        .build();
    let land = s.find_on_battlefield(P0, &OTAWARA_SOARING_CITY).unwrap();
    let s = tap_first(&s, land);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Otawara, channel: return an artifact, creature, enchantment or
/// planeswalker (any land is refused); {1} less per legendary creature.
#[test]
fn otawara_channel_returns_a_permanent() {
    for target in [GRIZZLY_BEARS, SPIRITED_COMPANION, THE_WANDERING_EMPEROR] {
        let s = Scenario::new()
            .hand(P0, &[OTAWARA_SOARING_CITY])
            .battlefield(P1, std::slice::from_ref(&target))
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let victim = s.find_on_battlefield(P1, &target).unwrap();
        let s =
            resolve_top(&channel(&s, &OTAWARA_SOARING_CITY, vec![Target::Object(victim)]).unwrap());
        assert!(s.find_in_hand(P1, &target).is_some(), "{target:?}");
    }
    let s = Scenario::new()
        .hand(P0, &[OTAWARA_SOARING_CITY])
        .battlefield(P1, &[PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let land = s.find_on_battlefield(P1, &PLAINS).unwrap();
    assert!(channel(&s, &OTAWARA_SOARING_CITY, vec![Target::Object(land)]).is_err());
}

/// Otawara, channel: three legendary creatures make it cost {U}.
#[test]
fn otawara_channel_costs_less_for_legends() {
    let s = Scenario::new()
        .hand(P0, &[OTAWARA_SOARING_CITY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, legend(1))
        .permanent(P0, legend(2))
        .permanent(P0, legend(3))
        .mana(P0, ManaType::Blue, 1)
        .build();
    let victim = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(channel(&s, &OTAWARA_SOARING_CITY, vec![Target::Object(victim)]).is_ok());
}

// ----- Roadside Reliquary -------------------------------------------------------

/// Roadside Reliquary: {T}: Add {C}.
#[test]
fn roadside_reliquary_taps_for_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[ROADSIDE_RELIQUARY])
        .build();
    let land = s.find_on_battlefield(P0, &ROADSIDE_RELIQUARY).unwrap();
    let s = tap_first(&s, land);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Roadside Reliquary: draws a card for an artifact and another for an
/// enchantment, each independently.
#[test]
fn roadside_reliquary_draws_for_each_card_type_you_control() {
    for (extra, draws) in [
        (vec![ORNITHOPTER, SPIRITED_COMPANION], 2),
        (vec![ORNITHOPTER], 1),
        (vec![SPIRITED_COMPANION], 1),
        (vec![BEAR_CUB], 0),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[ROADSIDE_RELIQUARY])
            .battlefield(P0, &extra)
            .library(P0, &[MOUNTAIN, FOREST, ISLAND])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let land = s.find_on_battlefield(P0, &ROADSIDE_RELIQUARY).unwrap();
        let before = s.player(P0).hand.len();
        let i = ability_index(&s, land, "Sacrifice this land");
        let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
        assert!(s.find_on_battlefield(P0, &ROADSIDE_RELIQUARY).is_none());
        assert_eq!(s.player(P0).hand.len(), before + draws, "{extra:?}");
    }
}

// ----- Sokenzan, Crucible of Defiance -------------------------------------------

/// Sokenzan: {T}: Add {R}.
#[test]
fn sokenzan_taps_for_red() {
    let s = Scenario::new()
        .battlefield(P0, &[SOKENZAN_CRUCIBLE_OF_DEFIANCE])
        .build();
    let land = s
        .find_on_battlefield(P0, &SOKENZAN_CRUCIBLE_OF_DEFIANCE)
        .unwrap();
    let s = tap_first(&s, land);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Sokenzan, channel: two 1/1 colorless Spirits with haste until end of
/// turn.
#[test]
fn sokenzan_channel_makes_two_hasty_spirits() {
    let s = Scenario::new()
        .hand(P0, &[SOKENZAN_CRUCIBLE_OF_DEFIANCE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&channel(&s, &SOKENZAN_CRUCIBLE_OF_DEFIANCE, vec![]).unwrap());
    let spirits: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Spirit Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(spirits.len(), 2);
    for spirit in spirits {
        assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(1), Some(1)));
        assert!(s.has_keyword(spirit, Keyword::Haste));
    }
}

/// Sokenzan, channel: two legendary creatures make it cost {1}{R}.
#[test]
fn sokenzan_channel_costs_less_for_legends() {
    let s = Scenario::new()
        .hand(P0, &[SOKENZAN_CRUCIBLE_OF_DEFIANCE])
        .permanent(P0, legend(1))
        .permanent(P0, legend(2))
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    assert!(channel(&s, &SOKENZAN_CRUCIBLE_OF_DEFIANCE, vec![]).is_ok());
}

// ----- Takenuma, Abandoned Mire -------------------------------------------------

/// Takenuma: {T}: Add {B}.
#[test]
fn takenuma_taps_for_black() {
    let s = Scenario::new()
        .battlefield(P0, &[TAKENUMA_ABANDONED_MIRE])
        .build();
    let land = s.find_on_battlefield(P0, &TAKENUMA_ABANDONED_MIRE).unwrap();
    let s = tap_first(&s, land);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
}

/// Takenuma, channel: mill three, then return a creature or planeswalker
/// card from your graveyard to your hand (the milled cards included).
#[test]
fn takenuma_channel_mills_and_returns_a_creature_or_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[TAKENUMA_ABANDONED_MIRE])
        .graveyard(P0, &[THE_WANDERING_EMPEROR, ORNITHOPTER])
        .library(P0, &[FOREST, GRIZZLY_BEARS, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&channel(&s, &TAKENUMA_ABANDONED_MIRE, vec![]).unwrap());
    // Three cards milled.
    assert_eq!(s.player(P0).library.len(), 1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let emperor = s.find_in_graveyard(P0, &THE_WANDERING_EMPEROR).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    // A land isn't a choice.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &THE_WANDERING_EMPEROR).is_some());
    let _ = emperor;
}

/// Takenuma, channel: with two legendary creatures it costs {1}{B}.
#[test]
fn takenuma_channel_costs_less_for_legends() {
    let s = Scenario::new()
        .hand(P0, &[TAKENUMA_ABANDONED_MIRE])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .permanent(P0, legend(1))
        .permanent(P0, legend(2))
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    assert!(channel(&s, &TAKENUMA_ABANDONED_MIRE, vec![]).is_ok());
}
