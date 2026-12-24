//! Behaviour tests for the colorless Onslaught (ONS) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Riptide Replicator: X charge counters, and X/X tokens of the chosen
/// color and type, X counted as the ability resolves.
#[test]
fn riptide_replicator_makes_tokens_as_big_as_its_counters() {
    let s = Scenario::new()
        .hand(P0, &[RIPTIDE_REPLICATOR])
        .mana(P0, ManaType::Colorless, 11)
        .build();
    let s = cast_x(&s, P0, &RIPTIDE_REPLICATOR, vec![], 3, Payment::from_pool());
    let s = resolve_top(&s);
    let green = Color::ALL.iter().position(|c| *c == Color::Green).unwrap();
    let s = name(&option(&s, P0, green), P0, "Beast");
    let id = s.find_on_battlefield(P0, &RIPTIDE_REPLICATOR).unwrap();
    let i = ability_index(&s, id, "Create an X/X");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let c = s.characteristics(*s.battlefield.last().unwrap()).unwrap();
    assert_eq!((c.power, c.toughness), (Some(3), Some(3)));
    assert_eq!(
        (c.name.as_str(), &c.colors),
        ("Beast Token", &vec![Color::Green])
    );
}

/// Cryptic Gateway: the card must share a type with each creature tapped.
#[test]
fn cryptic_gateway_needs_a_type_shared_with_each() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTIC_GATEWAY, GOBLIN_PIKER, ELVISH_WARRIOR])
        .hand(P0, &[GOBLIN_PYROMANCER, ELVISH_WARRIOR])
        .build();
    let (piker, elf) = (bf(&s, P0, &GOBLIN_PIKER), bf(&s, P0, &ELVISH_WARRIOR));
    let gateway = bf(&s, P0, &CRYPTIC_GATEWAY);
    let i = ability_index(&s, gateway, "Tap two");
    let s = resolve_top(&activate(&s, P0, gateway, i, vec![], tapping(&[piker, elf])).unwrap());
    let put = |card: &OracleId| GameAction::ChooseObjects {
        player: P0,
        objects: vec![s.find_in_hand(P0, card).unwrap()],
    };
    // A Goblin Wizard shares a type with the Goblin Warrior only.
    assert!(apply(&s, put(&GOBLIN_PYROMANCER), &ApplyFlags::NONE).is_err());
    let s = act(&s, put(&ELVISH_WARRIOR));
    assert_eq!(s.creatures_controlled_by(P0).len(), 3);
}

/// Dream Chisel: your face-down creature spells cost {1} less.
#[test]
fn dream_chisel_makes_morphs_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_CHISEL])
        .hand(P0, &[TOWERING_BALOTH])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let (s, id) = play_face_down(&s, P0, &TOWERING_BALOTH);
    assert!(s.object(id).unwrap().face_down);
}

/// Tribal Golem: an ability for each type you control.
#[test]
fn tribal_golem_learns_from_your_tribes() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIBAL_GOLEM, FUGITIVE_WIZARD, SCATHE_ZOMBIES])
        .battlefield(P1, &[GOBLIN_PIKER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let golem = bf(&s, P0, &TRIBAL_GOLEM);
    assert!(s.has_keyword(golem, Keyword::Flying));
    assert!(!s.has_keyword(golem, Keyword::Haste));
    assert!(use_ability(&s, P0, &TRIBAL_GOLEM, "Regenerate", vec![]).is_ok());
}

/// Grand Coliseum: any color, for 1 damage.
#[test]
fn grand_coliseum_hurts_for_colored_mana() {
    let s = Scenario::new().battlefield(P0, &[GRAND_COLISEUM]).build();
    let land = bf(&s, P0, &GRAND_COLISEUM);
    let abilities = s.characteristics(land).unwrap().abilities.len();
    let s = activate_for_mana(
        &s,
        P0,
        land,
        abilities - 1,
        Payment::default(),
        ManaType::Blue,
    );
    let s = s.unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Starlit Sanctum: the sacrificed Cleric's toughness, or its power.
#[test]
fn starlit_sanctum_uses_the_sacrificed_clerics_size() {
    let s = Scenario::new()
        .battlefield(P0, &[STARLIT_SANCTUM, DAUNTING_DEFENDER, DISCIPLE_OF_GRACE])
        .mana(P0, ManaType::White, 1)
        .build();
    let (sanctum, disciple) = (bf(&s, P0, &STARLIT_SANCTUM), bf(&s, P0, &DISCIPLE_OF_GRACE));
    let i = ability_index(&s, sanctum, "gain life");
    let s = activate(&s, P0, sanctum, i, vec![], sacrificing(disciple)).unwrap();
    assert_eq!(resolve_top(&s).player(P0).life, 22);
}
