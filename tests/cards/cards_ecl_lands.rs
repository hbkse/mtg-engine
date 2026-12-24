//! Behaviour tests for the Lorwyn Eclipsed (ECL) lands: each test plays the
//! land, taps it or spends its mana and checks the result against its
//! oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The shock lands (Blood Crypt, Hallowed Fountain, Overgrown Tomb, Temple
/// Garden): "({T}: Add [A] or [B].) As this land enters, you may pay 2
/// life. If you don't, it enters tapped."; each has its two basic land
/// types.
#[test]
fn ecl_shock_lands_pay_two_life_or_enter_tapped() {
    for (land, types, colors) in [
        (
            BLOOD_CRYPT,
            ["Swamp", "Mountain"],
            [ManaType::Black, ManaType::Red],
        ),
        (
            HALLOWED_FOUNTAIN,
            ["Plains", "Island"],
            [ManaType::White, ManaType::Blue],
        ),
        (
            OVERGROWN_TOMB,
            ["Swamp", "Forest"],
            [ManaType::Black, ManaType::Green],
        ),
        (
            TEMPLE_GARDEN,
            ["Forest", "Plains"],
            [ManaType::Green, ManaType::White],
        ),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let played = play_land(&s, P0, &land);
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
        let chars = paid.characteristics(id).unwrap();
        for t in types {
            assert!(chars.subtypes.iter().any(|st| st == t), "{t}");
        }
        assert_eq!(paid.mana_choices(id, 0), colors.to_vec());
        let tapped = activate_for_mana(&paid, P0, id, 0, Payment::default(), colors[1]).unwrap();
        assert_eq!(tapped.player(P0).mana_pool.total(), 1);

        let declined = option(&played, P0, 0);
        let id = declined.find_on_battlefield(P0, &land).unwrap();
        assert!(declined.object(id).unwrap().tapped);
        assert_eq!(declined.player(P0).life, 20);
    }
}

fn test_goblin() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-goblin"),
        "Test Goblin",
        "{1}",
        &["Goblin"],
        1,
        1,
    )
}

/// Eclipsed Realms: "As this land enters, choose Elemental, Elf, Faerie,
/// Giant, Goblin, Kithkin, Merfolk, or Treefolk. {T}: Add {C}. {T}: Add one
/// mana of any color. Spend this mana only to cast a spell of the chosen
/// type or activate an ability of a source of the chosen type."
#[test]
fn eclipsed_realms_colored_mana_only_for_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[ECLIPSED_REALMS, BEAR_CUB])
        .card_in_hand(P0, test_goblin())
        .battlefield(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &ECLIPSED_REALMS);
    let realms = enter_choice_for(&s, &ECLIPSED_REALMS);
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Bear".into()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "Bear isn't one of the eight"
    );
    let s = name(&s, P0, "Goblin");
    let from_realms = |color: Option<ManaType>, ability: usize| Payment {
        mana_sources: vec![ManaSource::new(realms, ability, color)],
        ..Payment::default()
    };
    // {T}: Add {C}.
    let c = activate(&s, P0, realms, 1, vec![], Payment::default()).unwrap();
    assert_eq!(c.player(P0).mana_pool.total(), 1);
    // The colored mana can't pay for a Bear.
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let mut both = from_realms(Some(ManaType::Green), 2);
    both.mana_sources.push(ManaSource::new(forest, 0, None));
    assert!(matches!(
        cast_from(&s, P0, bear, vec![], both),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    // It pays for a Goblin.
    let goblin = s.find_in_hand_named(P0, "Test Goblin").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, goblin, vec![], from_realms(Some(ManaType::Red), 2)).unwrap(),
    );
    assert!(s.find_on_battlefield_named(P0, "Test Goblin").is_some());
}
