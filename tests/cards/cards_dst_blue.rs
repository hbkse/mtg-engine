//! Behaviour tests for the blue Darksteel (DST) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Activates the ability `fragment` names, paid from the pool.
fn using(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> GameState {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, Payment::from_pool()).unwrap_or_else(|e| panic!("{e}"))
}

/// Carry Away takes the Equipment and unattaches it.
#[test]
fn carry_away_takes_the_equipment_off() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P1, &SKULLCLAMP, P1, &HILL_GIANT)
        .hand(P0, &[CARRY_AWAY])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let clamp = on(&s, P1, &SKULLCLAMP);
    let s = go(&s, P0, &CARRY_AWAY, vec![Target::Object(clamp)]);
    let s = resolve_top(&resolve_top(&s));
    assert!(has(&s, P0, &SKULLCLAMP));
    assert_eq!(s.object(clamp).unwrap().attached_to, None);
    assert_eq!(s.power(on(&s, P1, &HILL_GIANT)), Some(3));
}

/// Neurok Transmuter: only an artifact creature can stop being an artifact.
#[test]
fn neurok_transmuter_works_both_ways() {
    let s = Scenario::new()
        .battlefield(P0, &[NEUROK_TRANSMUTER, HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let it = on(&s, P0, &NEUROK_TRANSMUTER);
    let giant = Target::Object(on(&s, P0, &HILL_GIANT));
    let blue = ability_index(&s, it, "becomes blue");
    assert!(activate(&s, P0, it, blue, vec![giant], Payment::from_pool()).is_err());
    let s = resolve_top(&using(&s, P0, it, "becomes an artifact", vec![giant]));
    let s = resolve_top(&using(&s, P0, it, "becomes blue", vec![giant]));
    let c = s.characteristics(on(&s, P0, &HILL_GIANT)).unwrap();
    assert_eq!(c.colors, [Color::Blue]);
    assert!(!c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
}

/// Reshape: the sacrifice is a cost, and X bounds the search.
#[test]
fn reshape_finds_an_artifact_up_to_x() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .hand(P0, &[RESHAPE])
        .library(P0, &[DARKSTEEL_INGOT, CHROME_MOX, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let thopter = on(&s, P0, &ORNITHOPTER);
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(thopter)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_x(&s, P0, &RESHAPE, vec![], 2, paid));
    let ingot = find_in_library(&s, P0, &DARKSTEEL_INGOT).unwrap();
    let mox = find_in_library(&s, P0, &CHROME_MOX).unwrap();
    let pick = |c| {
        let answer = GameAction::ChooseObjects {
            player: P0,
            objects: vec![c],
        };
        apply(&s, answer, &ApplyFlags::NONE)
    };
    assert!(pick(ingot).is_err());
    assert!(has(&pick(mox).unwrap(), P0, &CHROME_MOX));
}

/// Vedalken Engineer's mana is for artifact spells and abilities of
/// artifacts, not of artifact cards elsewhere (109.2).
#[test]
fn vedalken_engineer_mana_is_only_for_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[VEDALKEN_ENGINEER, ICY_MANIPULATOR, SHIVAN_DRAGON])
        .hand(P0, &[SOL_RING, LIGHTNING_BOLT, RAUGRIN_CRYSTAL])
        .build();
    let engineer = on(&s, P0, &VEDALKEN_ENGINEER);
    let s = activate_for_mana(&s, P0, engineer, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    let face = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, face, Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()).is_ok());
    let dragon = on(&s, P0, &SHIVAN_DRAGON);
    let breathe = ability_index(&s, dragon, "{R}");
    assert!(activate(&s, P0, dragon, breathe, vec![], Payment::from_pool()).is_err());
    let icy = on(&s, P0, &ICY_MANIPULATOR);
    let _ = using(&s, P0, icy, "Tap target", vec![Target::Object(dragon)]);
    let crystal = s.find_in_hand(P0, &RAUGRIN_CRYSTAL).unwrap();
    let cycling = ability_index(&s, crystal, "ycling");
    assert!(
        activate(&s, P0, crystal, cycling, vec![], Payment::from_pool()).is_err(),
        "an artifact card in hand isn't an artifact"
    );
}
