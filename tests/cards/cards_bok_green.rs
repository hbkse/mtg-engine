//! Behaviour tests for the green Betrayers of Kamigawa (BOK) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn kodama_dies_with(kamis: usize, murder: &OracleId, mana: ManaType) -> GameState {
    let mut spirits = vec![KODAMA_OF_THE_CENTER_TREE];
    spirits.extend(vec![KAMI_OF_LUNACY; kamis]);
    let s = Scenario::new()
        .battlefield(P0, &spirits)
        .battlefield(P1, &[KAMI_OF_LUNACY])
        .hand(P0, std::slice::from_ref(murder))
        .mana(P0, mana, 4)
        .build();
    let kodama = s
        .find_on_battlefield(P0, &KODAMA_OF_THE_CENTER_TREE)
        .unwrap();
    assert_eq!(s.power(kodama), Some(kamis as i32 + 1));
    let targets = if *murder == MURDER {
        vec![Target::Object(kodama)]
    } else {
        vec![]
    };
    resolve_top(&cast(&s, P0, murder, targets, Payment::from_pool()))
}

/// Whether Kodama's own soulshift may target Kodama (mana value 5).
fn returns_itself(s: &GameState) -> bool {
    let id = *s
        .player(P0)
        .graveyard
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Kodama of the Center Tree")
        .unwrap();
    let a = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(id)],
    };
    apply(s, a, &ApplyFlags::NONE).is_ok()
}

/// Kodama of the Center Tree: X counts it, as it was on the battlefield, so
/// with five Spirits it can return itself (mana value 5) and with four it
/// can't; an opponent's Spirits don't count.
#[test]
fn kodama_of_the_center_tree_counts_itself() {
    assert!(returns_itself(&kodama_dies_with(
        4,
        &MURDER,
        ManaType::Black
    )));
    assert!(!returns_itself(&kodama_dies_with(
        3,
        &MURDER,
        ManaType::Black
    )));
}

/// Rule 603.10a: Spirits that die at the same time as Kodama count for X.
#[test]
fn kodama_of_the_center_tree_dies_with_its_spirits() {
    let mut s = kodama_dies_with(4, &WRATH_OF_GOD, ManaType::White);
    let mut x = None;
    // The other four Kami have soulshift 5 (six triggers with P1's).
    while let Some(Decision::TriggerTargets { player, .. }) = &s.pending {
        let player = *player;
        if s.pending_triggers
            .iter()
            .all(|t| t.source_name != "Kodama of the Center Tree")
        {
            break;
        }
        if s.pending_triggers[0].source_name == "Kodama of the Center Tree" {
            x = Some(s.pending_triggers[0].x);
        }
        let kodama = *s
            .player(player)
            .graveyard
            .iter()
            .find(|id| s.object(**id).unwrap().card.name == "Kodama of the Center Tree")
            .unwrap();
        s = choose_targets(&s, player, vec![Target::Object(kodama)]);
    }
    assert_eq!(x, Some(5));
}

const PUPIL: OracleId = BUDOKA_PUPIL_ICHIGA_WHO_TOPPLES_OAKS;

/// Budoka Pupil: a ki counter for each Spirit or Arcane spell, if you want
/// it; with two at an end step you may flip it, and Ichiga spends the
/// counters it keeps.
#[test]
fn budoka_pupil_flips_with_two_ki_counters() {
    let ki = CounterKind::Named("ki".into());
    let spell = |n: &str, t: &str| CardDefinition::creature(OracleId::new(n), n, "{0}", &[t], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[PUPIL])
        .card_in_hand(P0, spell("ghost", "Spirit"))
        .card_in_hand(P0, spell("elf", "Elf"))
        .counters(P0, &PUPIL, ki.clone(), 1)
        .build();
    let id = s.find_on_battlefield(P0, &PUPIL).unwrap();
    let elf = s.find_in_hand_named(P0, "elf").unwrap();
    let s = cast_from(&s, P0, elf, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1, "neither Spirit nor Arcane");
    let s = resolve_top(&s);
    let ghost = s.find_in_hand_named(P0, "ghost").unwrap();
    let s = resolve_top(&cast_from(&s, P0, ghost, vec![], Payment::default()).unwrap());
    let declined = resolve_stack(&option(&s, P0, 0));
    let to_end = |s: &GameState| advance_until(s, |s| s.turn.step == Step::End);
    assert!(to_end(&declined).stack.is_empty(), "one counter isn't two");
    let s = to_end(&resolve_stack(&option(&s, P0, 1)));
    let s = resolve_top(&s);
    assert!(!option(&s, P0, 0).object(id).unwrap().flipped);
    let s = option(&s, P0, 1);
    assert_eq!(face_name(&s, id), "Ichiga, Who Topples Oaks");
    assert!(s.has_keyword(id, Keyword::Trample));
    let i = ability_index(&s, id, "Remove a ki counter");
    let s = activate(&s, P0, id, i, vec![Target::Object(id)], Payment::default()).unwrap();
    assert_eq!(s.object(id).unwrap().counter(&ki), 1);
    assert_eq!(resolve_top(&s).power(id), Some(6));
}

#[test]
fn roar_of_jukai_pumps_blocked_creatures_if_you_control_a_forest() {
    for forest in [true, false] {
        let lands: &[OracleId] = if forest { &[FOREST] } else { &[] };
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P0, lands)
            .battlefield(P1, &[WALL_OF_STONE])
            .hand(P0, &[ROAR_OF_JUKAI])
            .build();
        let on = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
        let (bears, giant, wall) = (
            on(P0, &GRIZZLY_BEARS),
            on(P0, &HILL_GIANT),
            on(P1, &WALL_OF_STONE),
        );
        let s = block(
            &to_declare_blockers(&attack(&s, P0, &[bears, giant], P1)),
            P1,
            wall,
            bears,
        );
        let s = Scenario::new().mana(P0, ManaType::Green, 3).add_to(&s);
        let s = resolve_top(&cast(&s, P0, &ROAR_OF_JUKAI, vec![], Payment::from_pool()));
        assert_eq!(s.power(bears), Some(if forest { 4 } else { 2 }));
        assert_eq!(s.power(giant), Some(3));
        assert_eq!(s.power(wall), Some(0));
    }
}
