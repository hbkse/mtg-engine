//! Behaviour tests for the green Fifth Dawn (5DN) cards.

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

/// Ouphe Vandals counters an artifact's ability and destroys the artifact.
#[test]
fn ouphe_vandals_breaks_the_source() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OUPHE_VANDALS])
        .battlefield(P1, &[GOBLIN_CHARBELCHER])
        .library(P1, &[HILL_GIANT, FOREST])
        .mana(P1, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let belcher = on(&s, P1, &GOBLIN_CHARBELCHER);
    let s = using(&s, P1, belcher, "Reveal", vec![Target::Player(P0)]);
    let ability = Target::Object(s.stack[0].ability_id.unwrap());
    let s = act(&s, GameAction::pass(P1));
    let ouphe = on(&s, P0, &OUPHE_VANDALS);
    let s = resolve_stack(&using(&s, P0, ouphe, "Counter target", vec![ability]));
    assert_eq!(s.player(P0).life, 20);
    assert!(!has(&s, P1, &GOBLIN_CHARBELCHER));
}

/// All Suns' Dawn: up to one card for each color, a two-colored card as
/// either.
#[test]
fn all_suns_dawn_returns_one_of_each_color() {
    let s = Scenario::new()
        .graveyard(P0, &[HILL_GIANT, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .hand(P0, &[ALL_SUNS_DAWN])
        .mana(P0, ManaType::Green, 5)
        .build();
    let of = |c: &OracleId| Target::Object(s.find_in_graveyard(P0, c).unwrap());
    let none = Target::Unchosen;
    let bad = vec![none, none, none, of(&HILL_GIANT), of(&LIGHTNING_BOLT)];
    assert!(try_cast(&s, P0, &ALL_SUNS_DAWN, bad, Payment::from_pool()).is_err());
    let good = vec![none, none, none, of(&HILL_GIANT), of(&GRIZZLY_BEARS)];
    let s = resolve_top(&go(&s, P0, &ALL_SUNS_DAWN, good));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Dawn's Reflection: the land's controller gets two more, any colors.
#[test]
fn dawns_reflection_adds_two() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &DAWNS_REFLECTION, P0, &FOREST)
        .build();
    let forest = on(&s, P0, &FOREST);
    let paid = Payment {
        additional: vec![AdditionalCost::TriggeredManaChoice {
            source: forest,
            mana: vec![ManaType::Red, ManaType::Blue],
        }],
        ..Payment::default()
    };
    let s = activate(&s, P0, forest, 0, vec![], paid).unwrap();
    assert!(s.stack.is_empty(), "a mana ability (605.1b)");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 3);
}

/// Tangle Asp destroys what it fought at end of combat.
#[test]
fn tangle_asp_poisons_what_it_blocks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SERRA_ANGEL, HILL_GIANT])
        .battlefield(P1, &[TANGLE_ASP])
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = resolve_top(&block(&s, P1, on(&s, P1, &TANGLE_ASP), giant));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(!has(&s, P0, &HILL_GIANT) && has(&s, P0, &SERRA_ANGEL));
}
