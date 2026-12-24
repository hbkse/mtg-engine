//! Behaviour tests for the colorless Murders at Karlov Manor (MKM) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Cryptex: "{T}, Collect evidence 3: Add one mana of any color. Put an
/// unlock counter on this artifact." and "Sacrifice this artifact: Surveil
/// 3, then draw three cards. Activate only if this artifact has five or
/// more unlock counters on it."
#[test]
fn cryptex_collects_evidence_for_mana_and_unlocks() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTEX])
        .graveyard(P0, &[MURDER, SHOCK])
        .unknown_library(P0, 6)
        .build();
    let cryptex = s.find_on_battlefield(P0, &CRYPTEX).unwrap();
    let murder = s.find_in_graveyard(P0, &MURDER).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let mana = s
        .abilities_of(cryptex)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let collecting = |cards: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::CollectEvidence(cards)],
        ..Payment::default()
    };
    // Rule 701.59b: Shock alone (1) can't collect evidence 3.
    assert!(
        apply(
            &s,
            GameAction::activate(P0, cryptex, mana)
                .mana_choice(ManaType::Red)
                .payment(collecting(vec![shock]))
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    // Rule 605.3a: a mana ability doesn't use the stack.
    let s = act(
        &s,
        GameAction::activate(P0, cryptex, mana)
            .mana_choice(ManaType::Red)
            .payment(collecting(vec![murder]))
            .build(),
    );
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    let unlock = CounterKind::Named("unlock".into());
    assert_eq!(s.object(cryptex).unwrap().counters.get(&unlock), Some(&1));
    let sacrifice = ability_index(&s, cryptex, "Sacrifice this artifact");
    assert!(activate(&s, P0, cryptex, sacrifice, vec![], Payment::default()).is_err());
    // With five unlock counters: surveil 3, then draw three.
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTEX])
        .counters(P0, &CRYPTEX, unlock, 5)
        .unknown_library(P0, 6)
        .build();
    let cryptex = s.find_on_battlefield(P0, &CRYPTEX).unwrap();
    let s = resolve_top(&activate(&s, P0, cryptex, sacrifice, vec![], Payment::default()).unwrap());
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &CRYPTEX).is_some());
}

/// Case of the Shattered Pact: "When this Case enters, search your library
/// for a basic land card, reveal it, put it into your hand, then shuffle."
#[test]
fn case_of_the_shattered_pact_fetches_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[CASE_OF_THE_SHATTERED_PACT])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CASE_OF_THE_SHATTERED_PACT,
        vec![],
        Payment::from_pool(),
    )));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap()],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a basic land"
    );
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// A {0} creature of one color.
fn one_color(color: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{color}")),
        &format!("Test {color}"),
        &format!("{{{color}}}"),
        &["Bear"],
        1,
        1,
    )
}

/// Case of the Shattered Pact: "To solve — There are five colors among
/// permanents you control." Four don't solve it; five do.
#[test]
fn case_of_the_shattered_pact_solves_with_five_colors() {
    let run = |colors: &[&str]| {
        let mut sc = Scenario::new().battlefield(P0, &[CASE_OF_THE_SHATTERED_PACT]);
        for c in colors {
            sc = sc.permanent(P0, one_color(c));
        }
        let s = sc.build();
        let case = s
            .find_on_battlefield(P0, &CASE_OF_THE_SHATTERED_PACT)
            .unwrap();
        is_solved(&through_end_step(&s), case)
    };
    assert!(!run(&["W", "U", "B", "R"]));
    assert!(run(&["W", "U", "B", "R", "G"]));
}

/// Case of the Shattered Pact: "Solved — At the beginning of combat on your
/// turn, target creature you control gains flying, double strike, and
/// vigilance until end of turn." Only once solved.
#[test]
fn case_of_the_shattered_pact_empowers_a_creature_at_combat_once_solved() {
    let run = |solved: bool| {
        let mut sc = Scenario::new().battlefield(P0, &[CASE_OF_THE_SHATTERED_PACT, GRIZZLY_BEARS]);
        if solved {
            sc = sc.solved(P0, &CASE_OF_THE_SHATTERED_PACT);
        }
        let s = sc.build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && (s.priority.is_some() || s.pending.is_some())
        });
        (s, bears)
    };
    let (s, _) = run(false);
    assert!(s.stack.is_empty() && s.pending.is_none());
    let (s, bears) = run(true);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    for k in [Keyword::Flying, Keyword::DoubleStrike, Keyword::Vigilance] {
        assert!(s.has_keyword(bears, k), "{k:?}");
    }
}

/// The ten MKM surveil duals: "({T}: Add {A} or {B}.) This land enters
/// tapped. When this land enters, surveil 1." They enter tapped, surveil 1
/// (a card may go to the graveyard or stay on top) and tap for either color.
#[test]
fn surveil_duals_enter_tapped_surveil_and_tap_for_either_color() {
    use ManaType::*;
    let lands = [
        (COMMERCIAL_DISTRICT, [Red, Green]),
        (ELEGANT_PARLOR, [Red, White]),
        (HEDGE_MAZE, [Green, Blue]),
        (LUSH_PORTICO, [Green, White]),
        (METICULOUS_ARCHIVE, [White, Blue]),
        (RAUCOUS_THEATER, [Black, Red]),
        (SHADOWY_BACKSTREET, [White, Black]),
        (THUNDERING_FALLS, [Blue, Red]),
        (UNDERCITY_SEWERS, [Blue, Black]),
        (UNDERGROUND_MORTUARY, [Black, Green]),
    ];
    for (land, colors) in lands {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
            .build();
        let s = play_land(&s, P0, &land);
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped, "{land} enters tapped");
        assert_eq!(s.mana_choices(id, 2), colors.to_vec());
        let s = resolve_top(&s);
        // Keep it on top.
        let kept = keep_all(&s);
        assert!(kept.player(P0).graveyard.is_empty());
        assert!(find_in_library(&kept, P0, &GRIZZLY_BEARS).is_some());
        // Put it into the graveyard.
        let top = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
        let binned = choose(&s, P0, vec![top]);
        assert!(binned.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
        assert!(find_in_library(&binned, P0, &GRIZZLY_BEARS).is_none());
    }
}

/// Each surveil dual taps for exactly its two colors, never a third.
#[test]
fn surveil_duals_tap_for_their_colors_only() {
    let s = Scenario::new().battlefield(P0, &[HEDGE_MAZE]).build();
    let maze = s.find_on_battlefield(P0, &HEDGE_MAZE).unwrap();
    assert!(
        activate_for_mana(&s, P0, maze, 2, Payment::default(), ManaType::Red).is_err(),
        "Hedge Maze makes {{G}} or {{U}}"
    );
    let s = activate_for_mana(&s, P0, maze, 2, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Gravestone Strider: "{1}: Add one mana of any color. Activate only once
/// each turn." (a mana ability).
#[test]
fn gravestone_strider_makes_any_color_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVESTONE_STRIDER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let strider = s.find_on_battlefield(P0, &GRAVESTONE_STRIDER).unwrap();
    let s = activate_for_mana(&s, P0, strider, 0, Payment::from_pool(), ManaType::Green).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert!(
        activate_for_mana(&s, P0, strider, 0, Payment::from_pool(), ManaType::Red).is_err(),
        "only once each turn"
    );
}

/// Gravestone Strider: "{2}, Exile this card from your graveyard: Exile
/// target card from a graveyard."
#[test]
fn gravestone_strider_exiles_a_graveyard_card_from_its_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[GRAVESTONE_STRIDER])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let strider = s.find_in_graveyard(P0, &GRAVESTONE_STRIDER).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ability = ability_index(&s, strider, "Exile target card");
    assert!(
        activate(
            &s,
            P0,
            strider,
            ability,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "a card on the battlefield isn't in a graveyard"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            strider,
            ability,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRAVESTONE_STRIDER).is_none());
    assert_eq!(s.exile.len(), 2);
}

/// Lumbering Laundry: "{2}: Until end of turn, you may look at face-down
/// creatures you don't control any time."
#[test]
fn lumbering_laundry_lets_you_look_at_face_down_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DEFENESTRATED_PHANTOM])
        .battlefield(P1, &[LUMBERING_LAUNDRY])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &DEFENESTRATED_PHANTOM).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Disguise),
                ..Payment::from_pool()
            })
            .build(),
    ));
    let face_down = *s.battlefield.last().unwrap();
    assert!(s.object(face_down).unwrap().face_down);
    assert!(!s.visible_to(face_down, P1));
    let laundry = s.find_on_battlefield(P1, &LUMBERING_LAUNDRY).unwrap();
    let ability = ability_index(&s, laundry, "look at face-down");
    let s = act(&s, GameAction::pass(P0));
    let s = activate(&s, P1, laundry, ability, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.visible_to(face_down, P1));
}

/// Lumbering Laundry: "Disguise {5}": cast face down for {3} as a 2/2 with
/// ward {2}, turned face up for {5} as the 4/5.
#[test]
fn lumbering_laundry_is_disguised_and_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[LUMBERING_LAUNDRY])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let card = s.find_in_hand(P0, &LUMBERING_LAUNDRY).unwrap();
    let disguise = || Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(5)));
    assert!(s.player(P0).mana_pool.is_empty());
}

/// Magnetic Snuffler: "When this creature enters, return target Equipment
/// card from your graveyard to the battlefield attached to this creature."
#[test]
fn magnetic_snuffler_returns_an_equipment_attached_to_itself() {
    let s = Scenario::new()
        .hand(P0, &[MAGNETIC_SNUFFLER])
        .graveyard(P0, &[THINKING_CAP, GRIZZLY_BEARS])
        .graveyard(P1, &[THINKING_CAP])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAGNETIC_SNUFFLER,
        vec![],
        Payment::from_pool(),
    ));
    let snuffler = s.find_on_battlefield(P0, &MAGNETIC_SNUFFLER).unwrap();
    let mine = s.find_in_graveyard(P0, &THINKING_CAP).unwrap();
    let theirs = s.find_in_graveyard(P1, &THINKING_CAP).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    for bad in [theirs, bears] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(mine)]));
    let cap = s.find_on_battlefield(P0, &THINKING_CAP).unwrap();
    assert_eq!(s.object(cap).unwrap().attached_to, Some(snuffler));
    assert_eq!(
        (s.power(snuffler), s.toughness(snuffler)),
        (Some(5), Some(6))
    );
}

/// Magnetic Snuffler: "Whenever you sacrifice an artifact, put a +1/+1
/// counter on this creature." Not for another type of permanent.
#[test]
fn magnetic_snuffler_grows_when_you_sacrifice_an_artifact() {
    let fodder = CardDefinition::creature(
        OracleId::new("test-fodder"),
        "Test Fodder",
        "{0}",
        &["Bear"],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![Cost::SacrificeThis],
        vec![],
        Effect::gain_life(1),
    ));
    let s = Scenario::new()
        .battlefield(P0, &[MAGNETIC_SNUFFLER, FOUND_FOOTAGE])
        .permanent(P0, fodder)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let snuffler = s.find_on_battlefield(P0, &MAGNETIC_SNUFFLER).unwrap();
    let footage = s.find_on_battlefield(P0, &FOUND_FOOTAGE).unwrap();
    let test_fodder = s.find_on_battlefield_named(P0, "Test Fodder").unwrap();
    let s = resolve_top(&activate(&s, P0, test_fodder, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(snuffler), Some(4), "a creature isn't an artifact");
    let ability = ability_index(&s, footage, "Sacrifice this artifact");
    let s = activate(&s, P0, footage, ability, vec![], Payment::from_pool()).unwrap();
    // The trigger is above the Clue's ability.
    let s = resolve_top(&s);
    assert_eq!(s.power(snuffler), Some(5));
}

/// Magnifying Glass: "{T}: Add {C}." and "{4}, {T}: Investigate."
#[test]
fn magnifying_glass_taps_for_mana_and_investigates() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGNIFYING_GLASS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let glass = s.find_on_battlefield(P0, &MAGNIFYING_GLASS).unwrap();
    let investigate = ability_index(&s, glass, "Investigate");
    assert!(
        activate(&s, P0, glass, investigate, vec![], Payment::from_pool()).is_err(),
        "{{4}} needs four mana"
    );
    let mana =
        activate_for_mana(&s, P0, glass, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Colorless), 4);
    let s = Scenario::new()
        .battlefield(P0, &[MAGNIFYING_GLASS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let glass = s.find_on_battlefield(P0, &MAGNIFYING_GLASS).unwrap();
    let s =
        resolve_top(&activate(&s, P0, glass, investigate, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(glass).unwrap().tapped);
    assert_eq!(s.battlefield.len(), 2);
    let clue = *s.battlefield.last().unwrap();
    assert!(
        s.object(clue)
            .unwrap()
            .card
            .subtypes
            .iter()
            .any(|t| t == "Clue")
    );
}

/// Sanitation Automaton: "When this creature enters, surveil 1."
#[test]
fn sanitation_automaton_surveils_one_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[SANITATION_AUTOMATON])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SANITATION_AUTOMATON,
        vec![],
        Payment::from_pool(),
    )));
    let top = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let binned = choose(&s, P0, vec![top]);
    assert!(binned.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let kept = keep_all(&s);
    assert!(kept.player(P0).graveyard.is_empty());
}

/// Thinking Cap: "Equipped creature gets +1/+2." "Equip Detective {1}"
/// attaches only to a Detective; "Equip {3}" to any creature you control.
#[test]
fn thinking_cap_equips_for_one_to_a_detective_and_for_three_to_any() {
    let detective = CardDefinition::creature(
        OracleId::new("test-detective"),
        "Test Detective",
        "{0}",
        &["Detective"],
        1,
        1,
    );
    let s = Scenario::new()
        .battlefield(P0, &[THINKING_CAP, GRIZZLY_BEARS])
        .permanent(P0, detective)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let cap = s.find_on_battlefield(P0, &THINKING_CAP).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sleuth = s.find_on_battlefield_named(P0, "Test Detective").unwrap();
    let quality = s
        .abilities_of(cap)
        .iter()
        .position(|a| matches!(a, Ability::EquipQuality { .. }))
        .unwrap();
    let equip = s
        .abilities_of(cap)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let go = |s: &GameState, ability, target| {
        activate(
            s,
            P0,
            cap,
            ability,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(go(&s, quality, bears).is_err(), "Bears aren't Detectives");
    let on_detective = resolve_top(&go(&s, quality, sleuth).unwrap());
    assert_eq!(on_detective.object(cap).unwrap().attached_to, Some(sleuth));
    assert_eq!(
        (on_detective.power(sleuth), on_detective.toughness(sleuth)),
        (Some(2), Some(3))
    );
    assert_eq!(on_detective.player(P0).mana_pool.total(), 5, "paid {{1}}");
    let on_bears = resolve_top(&go(&s, equip, bears).unwrap());
    assert_eq!(on_bears.object(cap).unwrap().attached_to, Some(bears));
    assert_eq!(
        (on_bears.power(bears), on_bears.toughness(bears)),
        (Some(3), Some(4))
    );
    assert_eq!(on_bears.player(P0).mana_pool.total(), 3, "paid {{3}}");
}

/// Public Thoroughfare: "This land enters tapped. When this land enters,
/// sacrifice it unless you tap an untapped artifact or land you control."
#[test]
fn public_thoroughfare_needs_an_artifact_or_land_tapped() {
    for helper in [FOREST, MAGNIFYING_GLASS] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, helper.clone()])
            .hand(P0, &[PUBLIC_THOROUGHFARE])
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let other = s.find_on_battlefield(P0, &helper).unwrap();
        let s = resolve_top(&play_land(&s, P0, &PUBLIC_THOROUGHFARE));
        let thoroughfare = s.find_on_battlefield(P0, &PUBLIC_THOROUGHFARE).unwrap();
        assert!(s.object(thoroughfare).unwrap().tapped, "enters tapped");
        assert_eq!(s.mana_choices(thoroughfare, 2).len(), 5);
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bears]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a creature that's neither"
        );
        let kept = choose(&s, P0, vec![other]);
        assert!(kept.object(other).unwrap().tapped);
        assert!(kept.find_on_battlefield(P0, &PUBLIC_THOROUGHFARE).is_some());
        let lost = choose(&s, P0, vec![]);
        assert!(lost.find_on_battlefield(P0, &PUBLIC_THOROUGHFARE).is_none());
        assert!(lost.find_in_graveyard(P0, &PUBLIC_THOROUGHFARE).is_some());
    }
}

/// Public Thoroughfare with only a creature to tap: it's sacrificed.
#[test]
fn public_thoroughfare_alone_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PUBLIC_THOROUGHFARE])
        .build();
    let s = resolve_top(&play_land(&s, P0, &PUBLIC_THOROUGHFARE));
    let s = match s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        }) => choose(&s, P0, vec![]),
        _ => s,
    };
    assert!(s.find_on_battlefield(P0, &PUBLIC_THOROUGHFARE).is_none());
}

/// Scene of the Crime: an Artifact Land - Clue that enters tapped; "{T}: Add
/// {C}."
#[test]
fn scene_of_the_crime_enters_tapped_and_taps_for_colorless() {
    let s = Scenario::new().hand(P0, &[SCENE_OF_THE_CRIME]).build();
    let s = play_land(&s, P0, &SCENE_OF_THE_CRIME);
    let scene = s.find_on_battlefield(P0, &SCENE_OF_THE_CRIME).unwrap();
    assert!(s.object(scene).unwrap().tapped);
    let types = &s.object(scene).unwrap().card.types;
    assert!(types.contains(&CardType::Artifact) && types.contains(&CardType::Land));
    let s = Scenario::new()
        .battlefield(P0, &[SCENE_OF_THE_CRIME])
        .build();
    let scene = s.find_on_battlefield(P0, &SCENE_OF_THE_CRIME).unwrap();
    let s = activate_for_mana(&s, P0, scene, 1, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Scene of the Crime: "{T}, Tap an untapped creature you control: Add one
/// mana of any color." Not a tapped or an opponent's creature.
#[test]
fn scene_of_the_crime_taps_a_creature_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SCENE_OF_THE_CRIME, GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let scene = s.find_on_battlefield(P0, &SCENE_OF_THE_CRIME).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let tapped = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let tapping = |id| Payment {
        additional: vec![AdditionalCost::Tap(vec![id])],
        ..Payment::from_pool()
    };
    for bad in [tapped, theirs] {
        assert!(activate_for_mana(&s, P0, scene, 2, tapping(bad), ManaType::Red).is_err());
    }
    let s = activate_for_mana(&s, P0, scene, 2, tapping(bears), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(s.object(scene).unwrap().tapped && s.object(bears).unwrap().tapped);
}

/// Scene of the Crime: "{2}, Sacrifice this land: Draw a card."
#[test]
fn scene_of_the_crime_sacrifices_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[SCENE_OF_THE_CRIME])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let scene = s.find_on_battlefield(P0, &SCENE_OF_THE_CRIME).unwrap();
    let s = resolve_top(&activate(&s, P0, scene, 3, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &SCENE_OF_THE_CRIME).is_some());
}

/// Branch of Vitu-Ghazi: "Disguise {3}" and "When this land is turned face
/// up, add two mana of any one color. Until end of turn, you don't lose
/// this mana as steps and phases end."
#[test]
fn branch_of_vitu_ghazi_is_disguised_and_adds_two_mana_when_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[BRANCH_OF_VITU_GHAZI])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let card = s.find_in_hand(P0, &BRANCH_OF_VITU_GHAZI).unwrap();
    let disguise = || Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    );
    assert!(!s.object(id).unwrap().face_down);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    // The trigger uses the stack; the mana is chosen as it resolves.
    let s = resolve_top(&s);
    // The color is always asked (W, U, B, R, G): blue, the second.
    assert!(s.pending.is_some(), "the color is chosen");
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);
    // It stays through the end of the step.
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Branch of Vitu-Ghazi face up: "{T}: Add {C}."
#[test]
fn branch_of_vitu_ghazi_taps_for_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[BRANCH_OF_VITU_GHAZI])
        .build();
    let id = s.find_on_battlefield(P0, &BRANCH_OF_VITU_GHAZI).unwrap();
    let s = activate_for_mana(&s, P0, id, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}
