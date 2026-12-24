//! Streets of New Capenna, colorless cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Paragon of Modernity: exactly three colors of mana spent to activate it
/// make the +1/+1 a counter; two colors don't.
#[test]
fn paragon_of_modernity_gets_a_counter_with_three_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[PARAGON_OF_MODERNITY, PLAINS, ISLAND, SWAMP, SWAMP])
        .build();
    let paragon = s.find_on_battlefield(P0, &PARAGON_OF_MODERNITY).unwrap();
    assert!(s.has_keyword(paragon, Keyword::Flying));
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let ability = ability_index(&s, paragon, "exactly three colors");

    let three = Payment::tap(&[plains, island, swamps[0]]);
    let s3 = resolve_top(&activate(&s, P0, paragon, ability, vec![], three).unwrap());
    assert_eq!(
        s3.object(paragon)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s3.power(paragon), Some(3));

    let two = Payment::tap(&[plains, swamps[0], swamps[1]]);
    let s2 = resolve_top(&activate(&s, P0, paragon, ability, vec![], two).unwrap());
    assert_eq!(
        s2.object(paragon)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(s2.power(paragon), Some(3), "+1/+1 until end of turn");
}

/// Luxior, Giada's Gift: the equipped planeswalker is a 0/0 creature with
/// +1/+1 for each counter on it (its loyalty counters), and its loyalty
/// abilities can still be activated (Luxior's reminder text, rule 606.3).
#[test]
fn luxior_makes_a_planeswalker_a_creature_with_its_loyalty_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[LUXIOR_GIADAS_GIFT, GARRUK_WILDSPEAKER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let luxior = s.find_on_battlefield(P0, &LUXIOR_GIADAS_GIFT).unwrap();
    let garruk = s.find_on_battlefield(P0, &GARRUK_WILDSPEAKER).unwrap();
    let walker = ability_index(&s, luxior, "Equip planeswalker");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            luxior,
            walker,
            vec![Target::Object(garruk)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(garruk), Some(3));
    assert_eq!(s.toughness(garruk), Some(3));
    // −1: a Beast; Garruk shrinks with its counters.
    let beast = ability_index(&s, garruk, "Create a 3/3");
    let s = resolve_top(&activate(&s, P0, garruk, beast, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(garruk), Some(2));
    assert!(s.permanents().any(|o| o.card.is_token));
}

/// Pays `n` mana of any kind from the pool.
fn pool(s: Scenario, n: u32) -> Scenario {
    s.mana(P0, ManaType::Colorless, n)
}

/// Equips `equipment` to `creature` (from the pool) and resolves it.
fn equip(s: &GameState, equipment: ObjectId, creature: ObjectId) -> GameState {
    let i = ability_index(s, equipment, "Equip");
    resolve_top(
        &activate(
            s,
            P0,
            equipment,
            i,
            vec![Target::Object(creature)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// Arc Spitter: the equipped attacker pings a creature blocking it, and only
/// one that's blocking it.
#[test]
fn arc_spitter_pings_a_blocker() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[ARC_SPITTER, HILL_GIANT, MOUNTAIN])
            .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB]),
        1,
    )
    .unknown_library(P0, 5)
    .unknown_library(P1, 5)
    .build();
    let spitter = s.find_on_battlefield(P0, &ARC_SPITTER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = equip(&s, spitter, giant);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, giant);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    });
    let i = ability_index(
        &s,
        giant,
        "deals 1 damage to target creature that's blocking it",
    );
    // The unblocking Bear Cub isn't a legal target.
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let pay = || Payment::tap(&[mountain]);
    assert!(activate(&s, P0, giant, i, vec![Target::Object(cub)], pay()).is_err());
    let s = resolve_top(&activate(&s, P0, giant, i, vec![Target::Object(bears)], pay()).unwrap());
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

/// Arc Spitter: a blocker can't ping the attacker it blocks ("blocking it"
/// means blocking the equipped creature).
#[test]
fn arc_spitter_cant_ping_what_the_holder_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, MOUNTAIN])
        .attached(P0, &ARC_SPITTER, P0, &BEAR_CUB)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[giant], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, cub, giant);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    });
    let i = ability_index(
        &s,
        cub,
        "deals 1 damage to target creature that's blocking it",
    );
    assert!(
        activate(
            &s,
            P0,
            cub,
            i,
            vec![Target::Object(giant)],
            Payment::tap(&[mountain])
        )
        .is_err(),
        "the Giant is blocked by the Cub, not blocking it"
    );
}

/// Brass Knuckles: casting it copies it (a token Equipment); double strike
/// needs two Equipment attached to the creature.
#[test]
fn brass_knuckles_gives_double_strike_with_two_equipment() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[BRASS_KNUCKLES]),
        6,
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &BRASS_KNUCKLES, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the spell and the copy trigger");
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    let knuckles = s.find_all_on_battlefield(P0, &BRASS_KNUCKLES);
    assert_eq!(knuckles.len(), 2);
    assert!(
        knuckles.iter().any(|k| s.object(*k).unwrap().card.is_token),
        "the copy is a token"
    );
    let s = equip(&s, knuckles[0], bears);
    assert!(!s.has_keyword(bears, Keyword::DoubleStrike));
    let s = equip(&s, knuckles[1], bears);
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
}

/// Cement Shoes: +3/+3, tapped at your end step, and it stays tapped.
#[test]
fn cement_shoes_taps_the_creature_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CEMENT_SHOES, P0, &BEAR_CUB)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(5)));
    assert!(!s.object(cub).unwrap().tapped);
    let s = through_end_step(&s);
    assert!(s.object(cub).unwrap().tapped, "tapped at the end step");
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!(s.object(cub).unwrap().tapped, "didn't untap");
}

/// Chrome Cat: an artifact creature that scries 1 when it enters.
#[test]
fn chrome_cat_scries() {
    let s = pool(
        Scenario::new()
            .hand(P0, &[CHROME_CAT])
            .unknown_library(P0, 3),
        3,
    )
    .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CHROME_CAT,
        vec![],
        Payment::from_pool(),
    )));
    let cat = s.find_on_battlefield(P0, &CHROME_CAT).unwrap();
    assert!(s.characteristics(cat).unwrap().has_type(CardType::Artifact));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Getaway Car: haste; attacking, it may return a creature that crewed it
/// (and only such a creature).
#[test]
fn getaway_car_returns_a_crew_member() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[GETAWAY_CAR, BEAR_CUB, GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let attack_car = |choice: Option<ObjectId>| {
        let s = setup();
        let car = s.find_on_battlefield(P0, &GETAWAY_CAR).unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert!(s.has_keyword(car, Keyword::Haste));
        let i = ability_index(&s, car, "Crew");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                car,
                i,
                vec![],
                Payment {
                    additional: vec![AdditionalCost::Tap(vec![cub])],
                    ..Payment::default()
                },
            )
            .unwrap(),
        );
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[car], P1);
        assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
        // The Grizzly Bears didn't crew it.
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bears)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let s = choose_targets(
            &s,
            P0,
            vec![choice.map_or(Target::Unchosen, Target::Object)],
        );
        (resolve_top(&s), cub)
    };
    let (s, cub) = attack_car(Some(setup().find_on_battlefield(P0, &BEAR_CUB).unwrap()));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let _ = cub;
    let (s, _) = attack_car(None);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Gilded Pinions: makes a Treasure when it enters; equipped creature flies.
#[test]
fn gilded_pinions_makes_a_treasure_and_grants_flying() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[GILDED_PINIONS]),
        4,
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GILDED_PINIONS,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    let pinions = s.find_on_battlefield(P0, &GILDED_PINIONS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Flying));
    let s = equip(&s, pinions, bears);
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Halo Scarab: from the graveyard, {2} and exile it for a Treasure; not
/// from the battlefield.
#[test]
fn halo_scarab_exiles_itself_for_a_treasure() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[HALO_SCARAB])
            .graveyard(P0, &[HALO_SCARAB]),
        2,
    )
    .build();
    let on_battlefield = s.find_on_battlefield(P0, &HALO_SCARAB).unwrap();
    let in_graveyard = s.find_in_graveyard(P0, &HALO_SCARAB).unwrap();
    let i = ability_index(&s, in_graveyard, "Exile this card from your graveyard");
    assert!(
        activate(&s, P0, on_battlefield, i, vec![], Payment::from_pool()).is_err(),
        "only from the graveyard"
    );
    let s = resolve_top(&activate(&s, P0, in_graveyard, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &HALO_SCARAB).is_none());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Ominous Parcel: {2}: fetch a basic land; {5}: 4 damage to a creature.
#[test]
fn ominous_parcel_fetches_a_land_or_deals_four() {
    let setup = |mana| {
        pool(
            Scenario::new()
                .battlefield(P0, &[OMINOUS_PARCEL])
                .battlefield(P1, &[SERRA_ANGEL])
                .library(P0, &[FOREST, FOREST]),
            mana,
        )
        .build()
    };
    let s = setup(2);
    let parcel = s.find_on_battlefield(P0, &OMINOUS_PARCEL).unwrap();
    let i = ability_index(&s, parcel, "Search your library");
    let s = resolve_top(&activate(&s, P0, parcel, i, vec![], Payment::from_pool()).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &OMINOUS_PARCEL).is_some());
    // The damage mode needs {5}.
    let s = setup(4);
    let parcel = s.find_on_battlefield(P0, &OMINOUS_PARCEL).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, parcel, "4 damage");
    assert!(
        activate(
            &s,
            P0,
            parcel,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = setup(5);
    let parcel = s.find_on_battlefield(P0, &OMINOUS_PARCEL).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            parcel,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Quick-Draw Dagger: flash; entering, it attaches to a creature you control,
/// which gains first strike until end of turn; equipped creature gets +1/+1.
#[test]
fn quick_draw_dagger_attaches_when_it_enters() {
    let s = pool(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[QUICK_DRAW_DAGGER]),
        3,
    )
    .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(
        s.find_in_hand(P0, &QUICK_DRAW_DAGGER).unwrap(),
        Keyword::Flash
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUICK_DRAW_DAGGER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(theirs)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.has_keyword(cub, Keyword::FirstStrike));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}

/// Scuttling Butler: double strike at the beginning of combat on your turn
/// only if you control two or more multicolored permanents.
#[test]
fn scuttling_butler_needs_two_multicolored_permanents() {
    let gold =
        |id: &str| CardDefinition::creature(OracleId::new(id), id, "{R}{W}", &["Human"], 1, 1);
    let run = |mine: usize, theirs: usize| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[SCUTTLING_BUTLER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        for n in 0..mine {
            sc = sc.permanent(P0, gold(&format!("gold-mine-{n}")));
        }
        for n in 0..theirs {
            sc = sc.permanent(P1, gold(&format!("gold-theirs-{n}")));
        }
        let s = sc.build();
        let butler = s.find_on_battlefield(P0, &SCUTTLING_BUTLER).unwrap();
        let mut s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
        });
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s.has_keyword(butler, Keyword::DoubleStrike)
    };
    assert!(!run(1, 0), "one isn't enough");
    assert!(run(2, 0));
    assert!(!run(1, 5), "an opponent's don't count");
}

/// Unlicensed Hearse: exiles up to two cards from a single graveyard, and its
/// power and toughness are the number of cards exiled with it.
#[test]
fn unlicensed_hearse_grows_with_exiled_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[UNLICENSED_HEARSE])
        .graveyard(P0, &[BEAR_CUB, SOL_RING])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let hearse = s.find_on_battlefield(P0, &UNLICENSED_HEARSE).unwrap();
    assert_eq!(s.characteristics(hearse).unwrap().power, Some(0));
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, hearse, "Exile up to two");
    assert!(
        activate(
            &s,
            P0,
            hearse,
            i,
            vec![Target::Object(cub), Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "from a single graveyard"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hearse,
            i,
            vec![Target::Object(cub), Target::Object(ring)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.characteristics(hearse).unwrap().power, Some(2));
    assert_eq!(s.characteristics(hearse).unwrap().toughness, Some(2));
}
