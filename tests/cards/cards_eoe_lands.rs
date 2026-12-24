//! Behaviour tests for the Edge of Eternities (EOE) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Secluded Starforge: "{2}, {T}, Tap X untapped artifacts you control:
/// Target creature gets +X/+0 until end of turn. Activate only as a
/// sorcery." and "{5}, {T}: Create a 2/2 colorless Robot artifact creature
/// token."
#[test]
fn secluded_starforge_pumps_by_the_artifacts_tapped_and_makes_robots() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SECLUDED_STARFORGE,
                BEAR_CUB,
                CHROMATIC_SPHERE,
                CHROMATIC_SPHERE,
            ],
        )
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let forge = s.find_on_battlefield(P0, &SECLUDED_STARFORGE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spheres = s.find_all_on_battlefield(P0, &CHROMATIC_SPHERE);
    let index = ability_index(&s, forge, "Tap X untapped artifacts");
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(spheres.clone())],
        ..Payment::from_pool()
    };
    let s = resolve_top(
        &activate_x(&s, P0, forge, index, vec![Target::Object(bear)], payment, 2).unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    assert!(spheres.iter().all(|id| s.object(*id).unwrap().tapped));

    let s = Scenario::new()
        .battlefield(P0, &[SECLUDED_STARFORGE])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let forge = s.find_on_battlefield(P0, &SECLUDED_STARFORGE).unwrap();
    let index = ability_index(&s, forge, "Create a 2/2");
    let s = resolve_top(&activate(&s, P0, forge, index, vec![], Payment::from_pool()).unwrap());
    let robot = s.find_on_battlefield_named(P0, "Robot Token").unwrap();
    assert_eq!(s.power(robot), Some(2));
    assert!(
        s.characteristics(robot)
            .unwrap()
            .has_type(CardType::Artifact)
    );
}

/// Plays `card` from P0's hand as a land.
fn play(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(s, GameAction::play_land(P0, id).build(), &ApplyFlags::NONE).unwrap()
}

/// The index of `source`'s mana ability with a mana cost (a Planet's 12+
/// ability), as `activate` counts it.
fn paid_mana_ability(s: &GameState, source: ObjectId) -> Option<usize> {
    s.abilities_of(source).iter().position(|a| match a {
        Ability::Activated(a) => {
            a.mana_ability && a.costs.iter().any(|c| matches!(c, Cost::Mana(_)))
        }
        _ => false,
    })
}

/// The shock lands: "({T}: Add {A} or {B}.) As this land enters, you may
/// pay 2 life. If you don't, it enters tapped."
#[test]
fn shock_lands_pay_two_life_or_enter_tapped() {
    use ManaType::*;
    for (land, colors) in [
        (BREEDING_POOL, [Green, Blue]),
        (GODLESS_SHRINE, [White, Black]),
        (SACRED_FOUNDRY, [Red, White]),
        (STOMPING_GROUND, [Red, Green]),
        (WATERY_GRAVE, [Blue, Black]),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let played = play(&s, &land);
        assert!(matches!(
            played.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::PayLifeOrEnterTapped(2),
                ..
            })
        ));
        let paid = option(&played, P0, 1);
        let id = paid.find_on_battlefield(P0, &land).unwrap();
        assert!(!paid.object(id).unwrap().tapped);
        assert_eq!(paid.player(P0).life, 18);
        assert_eq!(paid.mana_choices(id, 0), colors.to_vec());

        let declined = option(&played, P0, 0);
        let id = declined.find_on_battlefield(P0, &land).unwrap();
        assert!(declined.object(id).unwrap().tapped);
        assert_eq!(declined.player(P0).life, 20);
    }
}

/// Command Bridge: "This land enters tapped. When this land enters,
/// sacrifice it unless you tap an untapped permanent you control. {T}: Add
/// one mana of any color."
#[test]
fn command_bridge_needs_a_permanent_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[COMMAND_BRIDGE])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&play(&s, &COMMAND_BRIDGE));
    let bridge = s.find_on_battlefield(P0, &COMMAND_BRIDGE).unwrap();
    assert!(s.object(bridge).unwrap().tapped, "enters tapped");
    assert_eq!(s.mana_choices(bridge, 2).len(), 5);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ));

    // Tapping the Bear keeps the Bridge.
    let kept = choose(&s, P0, vec![bear]);
    assert!(kept.object(bear).unwrap().tapped);
    assert!(kept.find_on_battlefield(P0, &COMMAND_BRIDGE).is_some());

    // Tapping nothing sacrifices it.
    let lost = choose(&s, P0, vec![]);
    assert!(!lost.object(bear).unwrap().tapped);
    assert!(lost.find_on_battlefield(P0, &COMMAND_BRIDGE).is_none());
    assert!(lost.find_in_graveyard(P0, &COMMAND_BRIDGE).is_some());
}

/// Command Bridge with no other untapped permanent: it's sacrificed.
#[test]
fn command_bridge_alone_is_sacrificed() {
    let s = Scenario::new().hand(P0, &[COMMAND_BRIDGE]).build();
    let s = resolve_top(&play(&s, &COMMAND_BRIDGE));
    let s = match s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        }) => choose(&s, P0, vec![]),
        _ => s,
    };
    assert!(s.find_on_battlefield(P0, &COMMAND_BRIDGE).is_none());
}

/// The Planets enter tapped and tap for their colour.
#[test]
fn planets_enter_tapped_and_tap_for_their_color() {
    use ManaType::*;
    for (planet, color) in [
        (ADAGIA_WINDSWEPT_BASTION, White),
        (EVENDO_WAKING_HAVEN, Green),
        (KAVARON_MEMORIAL_WORLD, Red),
        (SUSUR_SECUNDI_VOID_ALTAR, Black),
        (UTHROS_TITANIC_GODCORE, Blue),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&planet))
            .build();
        let s = play(&s, &planet);
        let id = s.find_on_battlefield(P0, &planet).unwrap();
        assert!(s.object(id).unwrap().tapped, "{planet} enters tapped");
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&planet))
            .build();
        let id = s.find_on_battlefield(P0, &planet).unwrap();
        let s = activate_for_mana(&s, P0, id, 1, Payment::from_pool(), color).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(color), 1);
        assert!(
            s.abilities_of(id).contains(&Ability::station()),
            "{planet} has station"
        );
    }
}

/// Evendo, Waking Haven: "12+ | {G}, {T}: Add {G} for each creature you
/// control."
#[test]
fn evendo_adds_green_per_creature_at_twelve() {
    let charge = mtg_engine::mechanics::station::charge();
    let position = |n| {
        Scenario::new()
            .battlefield(P0, &[EVENDO_WAKING_HAVEN, BEAR_CUB, SERRA_ANGEL])
            .counters(P0, &EVENDO_WAKING_HAVEN, charge.clone(), n)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = position(11);
    let evendo = s.find_on_battlefield(P0, &EVENDO_WAKING_HAVEN).unwrap();
    assert_eq!(paid_mana_ability(&s, evendo), None);
    let s = position(12);
    let i = paid_mana_ability(&s, evendo).unwrap();
    let s = activate_for_mana(&s, P0, evendo, i, Payment::from_pool(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// Uthros, Titanic Godcore: "12+ | {U}, {T}: Add {U} for each artifact you
/// control."
#[test]
fn uthros_adds_blue_per_artifact_at_twelve() {
    let charge = mtg_engine::mechanics::station::charge();
    let position = |n| {
        Scenario::new()
            .battlefield(
                P0,
                &[
                    UTHROS_TITANIC_GODCORE,
                    CHROMATIC_SPHERE,
                    CHROMATIC_SPHERE,
                    BEAR_CUB,
                ],
            )
            .counters(P0, &UTHROS_TITANIC_GODCORE, charge.clone(), n)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let s = position(11);
    let uthros = s.find_on_battlefield(P0, &UTHROS_TITANIC_GODCORE).unwrap();
    assert_eq!(paid_mana_ability(&s, uthros), None);
    let s = position(12);
    let i = paid_mana_ability(&s, uthros).unwrap();
    let s = activate_for_mana(&s, P0, uthros, i, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);
}

/// Kavaron, Memorial World: "12+ | {1}{R}, {T}, Sacrifice a land: Create a
/// 2/2 colorless Robot artifact creature token, then creatures you control
/// get +1/+0 and gain haste until end of turn."
#[test]
fn kavaron_makes_a_robot_and_rallies() {
    let charge = mtg_engine::mechanics::station::charge();
    let position = |n| {
        Scenario::new()
            .battlefield(P0, &[KAVARON_MEMORIAL_WORLD, MOUNTAIN, BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .counters(P0, &KAVARON_MEMORIAL_WORLD, charge.clone(), n)
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = position(11);
    let kavaron = s.find_on_battlefield(P0, &KAVARON_MEMORIAL_WORLD).unwrap();
    assert!(
        !s.abilities_of(kavaron)
            .iter()
            .any(|a| matches!(a, Ability::Activated(a) if a.text.as_deref().is_some_and(|t| t.contains("Sacrifice a land"))))
    );
    let s = position(12);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, kavaron, "Sacrifice a land");
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(mountain)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, kavaron, i, vec![], payment).unwrap());
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    let robot = s.find_on_battlefield_named(P0, "Robot Token").unwrap();
    assert_eq!((s.power(robot), s.toughness(robot)), (Some(3), Some(2)));
    assert!(s.has_keyword(robot, Keyword::Haste));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert_eq!(s.power(theirs), Some(2), "only creatures you control");
}

/// Susur Secundi, Void Altar: "12+ | {1}{B}, {T}, Pay 2 life, Sacrifice a
/// creature: Draw cards equal to the sacrificed creature's power. Activate
/// only as a sorcery."
#[test]
fn susur_secundi_draws_the_sacrificed_power() {
    let charge = mtg_engine::mechanics::station::charge();
    let s = Scenario::new()
        .battlefield(P0, &[SUSUR_SECUNDI_VOID_ALTAR, SERRA_ANGEL])
        .counters(P0, &SUSUR_SECUNDI_VOID_ALTAR, charge, 12)
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P0, 10)
        .build();
    let altar = s
        .find_on_battlefield(P0, &SUSUR_SECUNDI_VOID_ALTAR)
        .unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, altar, "Sacrifice a creature");
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(angel)],
        ..Payment::from_pool()
    };
    let activated = activate(&s, P0, altar, i, vec![], payment.clone()).unwrap();
    assert_eq!(activated.player(P0).life, 18);
    let s2 = resolve_top(&activated);
    assert_eq!(s2.player(P0).hand.len(), 4, "Serra Angel's power");
    assert!(s2.find_in_graveyard(P0, &SERRA_ANGEL).is_some());

    // Only as a sorcery: not in combat.
    let combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[SUSUR_SECUNDI_VOID_ALTAR, SERRA_ANGEL])
        .counters(
            P0,
            &SUSUR_SECUNDI_VOID_ALTAR,
            mtg_engine::mechanics::station::charge(),
            12,
        )
        .mana(P0, ManaType::Black, 2)
        .build();
    let altar = combat
        .find_on_battlefield(P0, &SUSUR_SECUNDI_VOID_ALTAR)
        .unwrap();
    let angel = combat.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(angel)],
        ..Payment::from_pool()
    };
    assert!(activate(&combat, P0, altar, i, vec![], payment).is_err());
}

/// Adagia, Windswept Bastion: "12+ | {3}{W}, {T}: Create a token that's a
/// copy of target artifact or enchantment you control, except it's
/// legendary. Activate only as a sorcery."
#[test]
fn adagia_copies_an_artifact_as_legendary() {
    let charge = mtg_engine::mechanics::station::charge();
    let s = Scenario::new()
        .battlefield(P0, &[ADAGIA_WINDSWEPT_BASTION, CHROMATIC_SPHERE])
        .counters(P0, &ADAGIA_WINDSWEPT_BASTION, charge, 12)
        .mana(P0, ManaType::White, 4)
        .build();
    let adagia = s
        .find_on_battlefield(P0, &ADAGIA_WINDSWEPT_BASTION)
        .unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let i = ability_index(&s, adagia, "Create a token that's a copy");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            adagia,
            i,
            vec![Target::Object(sphere)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let spheres = s.find_all_on_battlefield(P0, &CHROMATIC_SPHERE);
    assert_eq!(spheres.len(), 2);
    let copy = spheres.into_iter().find(|id| *id != sphere).unwrap();
    assert!(s.object(copy).unwrap().card.is_token);
    assert!(s.characteristics(copy).unwrap().is_legendary());
    assert!(!s.characteristics(sphere).unwrap().is_legendary());
}
