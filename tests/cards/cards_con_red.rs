//! Behaviour tests for the red Conflux (CON) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Quenchable Fire: "Quenchable Fire deals 3 damage to target player or
/// planeswalker. It deals an additional 3 damage to that player or
/// planeswalker at the beginning of your next upkeep step unless that
/// player or that planeswalker's controller pays {U} before that step."
/// Rulings: paying {U} is a special action, taken any time the player
/// has priority before the upkeep starts.
#[test]
fn quenchable_fire_deals_three_more_unless_quenched() {
    let s = Scenario::new()
        .hand(P0, &[QUENCHABLE_FIRE])
        .mana(P0, ManaType::Red, 4)
        .battlefield(P1, &[ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUENCHABLE_FIRE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert!(queries::special_actions(&s, P0).is_empty());
    // Unquenched: 3 more at P0's next upkeep.
    let burned = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    assert_eq!(burned.turn.step, Step::Upkeep);
    assert_eq!(resolve_top(&burned).player(P1).life, 14);
    // Quenched on P1's turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority == Some(P1));
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let index = queries::special_actions(&s, P1)[0].index;
    let s = act(
        &s,
        GameAction::TakeSpecialAction {
            player: P1,
            index,
            payment: Payment::tap(&[island]),
        },
    );
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert_eq!(s.player(P1).life, 17);
}

/// Quenchable Fire at a planeswalker: its controller may quench it.
#[test]
fn quenchable_fire_at_a_planeswalker_its_controller_pays() {
    let s = Scenario::new()
        .hand(P0, &[QUENCHABLE_FIRE])
        .mana(P0, ManaType::Red, 4)
        .battlefield(P1, &[AJANI_GOLDMANE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ajani = s.find_on_battlefield(P1, &AJANI_GOLDMANE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUENCHABLE_FIRE,
        vec![Target::Object(ajani)],
        Payment::from_pool(),
    ));
    assert!(queries::special_actions(&s, P0).is_empty());
    assert_eq!(queries::special_actions(&s, P1).len(), 1);
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn to_upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
    })
}

/// Bloodhall Ooze: at your upkeep a +1/+1 counter (may) for each of a black
/// and a green permanent you control; nothing without them.
#[test]
fn bloodhall_ooze_grows_with_black_and_green() {
    let run = |others: &[OracleId], accept: bool| {
        let mut all = vec![BLOODHALL_OOZE];
        all.extend_from_slice(others);
        let s = Scenario::new()
            .battlefield(P0, &all)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let ooze = bf(&s, P0, &BLOODHALL_OOZE);
        let mut t = settle(&to_upkeep(&s));
        for _ in 0..6 {
            if t.pending.is_some() {
                t = settle(&option(&t, P0, usize::from(accept)));
            } else {
                break;
            }
        }
        t.object(ooze)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(run(&[], true), 0);
    assert_eq!(run(&[SAVANNAH_LIONS], true), 0);
    assert_eq!(run(&[ROTTING_RATS], true), 1);
    assert_eq!(run(&[GRIZZLY_BEARS], true), 1);
    assert_eq!(run(&[ROTTING_RATS, GRIZZLY_BEARS], true), 2);
    assert_eq!(run(&[ROTTING_RATS], false), 0);
}

/// Dark Temper: 2 damage to a creature, or destroy it instead if you
/// control a black permanent (no damage at all then).
#[test]
fn dark_temper_destroys_with_a_black_permanent() {
    let run = |mine: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[DARK_TEMPER])
            .mana(P0, ManaType::Red, 3)
            .build();
        let giant = bf(&s, P1, &HILL_GIANT);
        let t = resolve_top(&cast(
            &s,
            P0,
            &DARK_TEMPER,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        t.object(giant).map(|o| o.damage)
    };
    // Without black: 2 damage, the 3/3 survives.
    assert_eq!(run(&[GRIZZLY_BEARS]), Some(2));
    // With black: destroyed.
    assert_eq!(run(&[ROTTING_RATS]), None);
}

/// Dragonsoul Knight: first strike; five-colour ability makes it a 7/5
/// flying, trampling Dragon (no longer a Human Knight) until end of turn.
#[test]
fn dragonsoul_knight_becomes_a_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONSOUL_KNIGHT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let k = bf(&s, P0, &DRAGONSOUL_KNIGHT);
    assert!(s.has_keyword(k, Keyword::FirstStrike));
    let i = ability_index(&s, k, "becomes a Dragon");
    let t = resolve_top(&activate(&s, P0, k, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((t.power(k), t.toughness(k)), (Some(7), Some(5)));
    assert!(t.has_keyword(k, Keyword::Flying) && t.has_keyword(k, Keyword::Trample));
    let c = t.characteristics(k).unwrap();
    assert!(c.has_subtype("Dragon"));
    assert!(!c.has_subtype("Human") && !c.has_subtype("Knight"));
    // It's back to normal next turn.
    let t = advance_until(&t, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!((t.power(k), t.toughness(k)), (Some(2), Some(2)));
    assert!(t.characteristics(k).unwrap().has_subtype("Human"));
}

/// Fiery Fall: 5 damage to a creature; basic landcycling {1}{R}.
#[test]
fn fiery_fall_damages_and_basic_landcycles() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FIERY_FALL])
        .mana(P0, ManaType::Red, 6)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = resolve_top(&cast(
        &s,
        P0,
        &FIERY_FALL,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let s = Scenario::new()
        .hand(P0, &[FIERY_FALL])
        .library(P0, &[GRIZZLY_BEARS, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &FIERY_FALL).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let t = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    assert_eq!(candidates.len(), 1);
    let t = choose(&t, P0, candidates);
    assert!(t.find_in_hand(P0, &MOUNTAIN).is_some());
    // Declining to find a land is allowed.
    let t2 = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let t2 = choose(&t2, P0, vec![]);
    assert!(t2.find_in_hand(P0, &MOUNTAIN).is_none());
}

/// Goblin Razerunners: {1}{R}, sacrifice a land: a +1/+1 counter; at your
/// end step it may deal damage equal to its counters to a player or
/// planeswalker (not a creature).
#[test]
fn goblin_razerunners_grows_and_burns() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_RAZERUNNERS, MOUNTAIN, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let g = bf(&s, P0, &GOBLIN_RAZERUNNERS);
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, g, "Sacrifice a land");
    let pay = |land| Payment {
        additional: vec![AdditionalCost::Sacrifice(land)],
        ..Payment::from_pool()
    };
    let t = resolve_top(&activate(&s, P0, g, i, vec![], pay(forest)).unwrap());
    assert_eq!((t.power(g), t.toughness(g)), (Some(4), Some(5)));
    assert!(t.find_on_battlefield(P0, &FOREST).is_none());
    // Twice (the second land is the Mountain).
    let mountain = bf(&t, P0, &MOUNTAIN);
    let t = resolve_top(&activate(&t, P0, g, i, vec![], pay(mountain)).unwrap());
    assert_eq!(
        t.object(g).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
    // Only your own land can be sacrificed.
    let bears = bf(&t, P1, &GRIZZLY_BEARS);
    assert!(activate(&t, P0, g, i, vec![], pay(bears)).is_err());
    // End step: 2 damage to the opponent (a creature can't be the target).
    let t = advance_until(&t, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(try_choose_targets(&t, vec![Target::Object(bears)]).is_err());
    let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
    let t = settle(&t);
    let t = option(&t, P0, 1);
    let t = settle(&t);
    assert_eq!(t.player(P1).life, 18);
}

fn try_choose_targets(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
}

// ----- Hellspark Elemental to Worldheart Phoenix -----

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Hellspark Elemental: trample and haste; sacrificed at the beginning of the
/// end step; unearth {1}{R} brings it back for one more attack (it's exiled).
#[test]
fn hellspark_elemental_attacks_then_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[HELLSPARK_ELEMENTAL])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let id = on_battlefield(&s, P0, &HELLSPARK_ELEMENTAL);
    assert!(s.has_keyword(id, Keyword::Trample));
    assert!(s.has_keyword(id, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HELLSPARK_ELEMENTAL).is_none());
    assert!(s.find_in_graveyard(P0, &HELLSPARK_ELEMENTAL).is_some());

    let s = Scenario::new()
        .graveyard(P0, &[HELLSPARK_ELEMENTAL])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_graveyard(P0, &HELLSPARK_ELEMENTAL).unwrap();
    let i = ability_index(&s, card, "nearth");
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, card, i)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(s.find_on_battlefield(P0, &HELLSPARK_ELEMENTAL).is_some());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &HELLSPARK_ELEMENTAL).is_none());
    assert!(
        s.find_in_graveyard(P0, &HELLSPARK_ELEMENTAL).is_none(),
        "exiled by unearth"
    );
}

/// Kranioceros: {1}{W}: +0/+3 until end of turn.
#[test]
fn kranioceros_toughens_up() {
    let s = Scenario::new()
        .battlefield(P0, &[KRANIOCEROS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = on_battlefield(&s, P0, &KRANIOCEROS);
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(2)));
    let i = ability_index(&s, id, "+0/+3");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
}

/// Molten Frame: destroys an artifact creature only (not a plain creature or
/// a noncreature artifact); Cycling {2}.
#[test]
fn molten_frame_destroys_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS, SOL_RING])
        .hand(P0, &[MOLTEN_FRAME])
        .mana(P0, ManaType::Red, 2)
        .build();
    let thopter = on_battlefield(&s, P1, &ORNITHOPTER);
    for illegal in [
        on_battlefield(&s, P1, &GRIZZLY_BEARS),
        on_battlefield(&s, P1, &SOL_RING),
    ] {
        assert!(
            try_cast(
                &s,
                P0,
                &MOLTEN_FRAME,
                vec![Target::Object(illegal)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOLTEN_FRAME,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());

    let s = Scenario::new()
        .hand(P0, &[MOLTEN_FRAME])
        .library(P0, &[FOREST; 4])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &MOLTEN_FRAME).unwrap();
    let i = ability_index(&s, card, "ycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &MOLTEN_FRAME).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Rakka Mar: haste; {R}, {T}: a 3/1 red Elemental token with haste.
#[test]
fn rakka_mar_makes_hasty_elementals() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKKA_MAR])
        .mana(P0, ManaType::Red, 1)
        .build();
    let rakka = on_battlefield(&s, P0, &RAKKA_MAR);
    assert!(s.has_keyword(rakka, Keyword::Haste));
    let i = ability_index(&s, rakka, "Elemental");
    let s = resolve_top(&activate(&s, P0, rakka, i, vec![], Payment::from_pool()).unwrap());
    let token = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Elemental Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(1)));
    assert!(s.has_keyword(token, Keyword::Haste));
    assert!(s.object(rakka).unwrap().tapped);
}

/// Toxic Iguanar: deathtouch only while you control a green permanent.
#[test]
fn toxic_iguanar_needs_a_green_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[TOXIC_IGUANAR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let iguanar = on_battlefield(&s, P0, &TOXIC_IGUANAR);
    assert!(
        !s.has_keyword(iguanar, Keyword::Deathtouch),
        "an opponent's green"
    );
    let s = Scenario::new()
        .battlefield(P0, &[TOXIC_IGUANAR, GRIZZLY_BEARS])
        .build();
    let iguanar = on_battlefield(&s, P0, &TOXIC_IGUANAR);
    assert!(s.has_keyword(iguanar, Keyword::Deathtouch));
    let s = Scenario::new()
        .battlefield(P0, &[TOXIC_IGUANAR, HILL_GIANT])
        .build();
    let iguanar = on_battlefield(&s, P0, &TOXIC_IGUANAR);
    assert!(
        !s.has_keyword(iguanar, Keyword::Deathtouch),
        "red isn't green"
    );
}

/// Viashino Slaughtermaster: double strike; {B}{G}: +1/+1, once each turn.
#[test]
fn viashino_slaughtermaster_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VIASHINO_SLAUGHTERMASTER])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let id = on_battlefield(&s, P0, &VIASHINO_SLAUGHTERMASTER);
    assert!(s.has_keyword(id, Keyword::DoubleStrike));
    let i = ability_index(&s, id, "+1/+1");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
}

/// Volcanic Fallout: can't be countered; 2 damage to each creature and each
/// player (you too).
#[test]
fn volcanic_fallout_hits_everything_and_cant_be_countered() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[VOLCANIC_FALLOUT])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let giant = on_battlefield(&s, P1, &HILL_GIANT);
    let s = cast(&s, P0, &VOLCANIC_FALLOUT, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert!(
        s.find_in_graveyard(P1, &COUNTERSPELL).is_some(),
        "it resolved"
    );
}

/// Voracious Dragon: devour 1; when it enters it deals damage to any target
/// equal to twice the Goblins it devoured.
#[test]
fn voracious_dragon_hurts_for_each_goblin_devoured() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGING_GOBLIN, GRIZZLY_BEARS])
        .hand(P0, &[VORACIOUS_DRAGON])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VORACIOUS_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    let s = choose(&s, P0, candidates);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let dragon = on_battlefield(&s, P0, &VORACIOUS_DRAGON);
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(6), Some(6)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert_eq!(s.player(P1).life, 18, "one Goblin devoured, 2 damage");

    // Nothing devoured: no damage.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VORACIOUS_DRAGON])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VORACIOUS_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20);
}

/// Wandering Goblins: Domain — {3}: +1/+0 for each basic land type you control.
#[test]
fn wandering_goblins_pump_with_domain() {
    let s = Scenario::new()
        .battlefield(P0, &[WANDERING_GOBLINS, FOREST, MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let id = on_battlefield(&s, P0, &WANDERING_GOBLINS);
    let i = ability_index(&s, id, "Domain");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(id), s.toughness(id)),
        (Some(2), Some(3)),
        "two types"
    );
}

/// Worldheart Phoenix: flying; castable from the graveyard only for
/// {W}{U}{B}{R}{G}, and then it enters with two +1/+1 counters.
#[test]
fn worldheart_phoenix_returns_from_the_graveyard_with_counters() {
    let s = Scenario::new()
        .graveyard(P0, &[WORLDHEART_PHOENIX])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_graveyard(P0, &WORLDHEART_PHOENIX).unwrap();
    // Not for its normal mana cost.
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], alt).unwrap());
    let phoenix = on_battlefield(&s, P0, &WORLDHEART_PHOENIX);
    assert_eq!((s.power(phoenix), s.toughness(phoenix)), (Some(4), Some(4)));
    assert!(s.has_keyword(phoenix, Keyword::Flying));

    // Cast from the hand for its mana cost: no counters.
    let s = Scenario::new()
        .hand(P0, &[WORLDHEART_PHOENIX])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WORLDHEART_PHOENIX,
        vec![],
        Payment::from_pool(),
    ));
    let phoenix = on_battlefield(&s, P0, &WORLDHEART_PHOENIX);
    assert_eq!((s.power(phoenix), s.toughness(phoenix)), (Some(2), Some(2)));
}
