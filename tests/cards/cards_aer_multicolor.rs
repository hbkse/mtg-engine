//! Behaviour tests for the multicolour Aether Revolt (AER) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Winding Constrictor: counters put on your artifacts and creatures, and
/// counters you get (energy), are one more each.
#[test]
fn winding_constrictor_adds_one_more() {
    let s = Scenario::new()
        .battlefield(P0, &[WINDING_CONSTRICTOR])
        .hand(P0, &[HARNESSED_LIGHTNING])
        .mana(P0, ManaType::Red, 2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARNESSED_LIGHTNING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).energy(), 4, "three plus one");
}

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn answer_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    settle(&s)
}

fn activate_ability(s: &GameState, card: &OracleId, text: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(s, id, text);
    settle(&activate(s, P0, id, i, targets, Payment::from_pool()).unwrap())
}

fn plus_one_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .count()
}

fn blocks_refused(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

// ----- Planeswalkers --------------------------------------------------------------

/// Ajani Unyielding: +2 takes the nonland permanents of the top three.
#[test]
fn ajani_unyielding_digs_for_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_UNYIELDING])
        .library(P0, &[GRIZZLY_BEARS, ISLAND, LIGHTNING_BOLT, FOREST])
        .build();
    let s = activate_ability(&s, &AJANI_UNYIELDING, "+2:", vec![]);
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards.clone()),
        _ => s,
    };
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_none());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Ajani Unyielding: -2 exiles a creature; its controller gains life equal
/// to its power.
#[test]
fn ajani_unyielding_exiles_and_gives_life() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_UNYIELDING])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = activate_ability(&s, &AJANI_UNYIELDING, "−2:", vec![Target::Object(giant)]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P1).life, 23);
}

/// Ajani Unyielding: -9 puts five +1/+1 counters on each of your creatures
/// and five loyalty counters on each other planeswalker you control.
#[test]
fn ajani_unyielding_ultimate() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_UNYIELDING, DOVIN_BAAN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &AJANI_UNYIELDING, CounterKind::Loyalty, 5)
        .build();
    let s = activate_ability(&s, &AJANI_UNYIELDING, "−9:", vec![]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let dovin = s.find_on_battlefield(P0, &DOVIN_BAAN).unwrap();
    assert_eq!(plus_one_counters(&s, bears), 5);
    assert_eq!(plus_one_counters(&s, giant), 0);
    assert_eq!(s.object(dovin).unwrap().counter(&CounterKind::Loyalty), 8);
}

/// Ajani, Valiant Protector: +2 on up to one creature, +1 reveals to a
/// creature card, -11 puts X counters (your life total) and gives trample.
#[test]
fn ajani_valiant_protector_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_VALIANT_PROTECTOR, GRIZZLY_BEARS])
        .library(P0, &[ISLAND, LIGHTNING_BOLT, HILL_GIANT, FOREST])
        .counters(P0, &AJANI_VALIANT_PROTECTOR, CounterKind::Loyalty, 7)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plus_two = activate_ability(
        &s,
        &AJANI_VALIANT_PROTECTOR,
        "+2:",
        vec![Target::Object(bears)],
    );
    assert_eq!(plus_one_counters(&plus_two, bears), 2);
    let none = activate_ability(&s, &AJANI_VALIANT_PROTECTOR, "+2:", vec![]);
    assert_eq!(plus_one_counters(&none, bears), 0);
    let reveal = activate_ability(&s, &AJANI_VALIANT_PROTECTOR, "+1:", vec![]);
    let reveal = if reveal.pending.is_some() {
        keep_all(&reveal)
    } else {
        reveal
    };
    assert!(reveal.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(reveal.player(P0).hand.len(), 1);
    let ult = activate_ability(
        &s,
        &AJANI_VALIANT_PROTECTOR,
        "−11:",
        vec![Target::Object(bears)],
    );
    assert_eq!(plus_one_counters(&ult, bears), 20);
    assert!(ult.has_keyword(bears, Keyword::Trample));
}

/// Tezzeret the Schemer: +1 makes an Etherium Cell; -2 gives +X/-X.
#[test]
fn tezzeret_the_schemer_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_THE_SCHEMER, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let plus = activate_ability(&s, &TEZZERET_THE_SCHEMER, "+1:", vec![]);
    assert_eq!(named_count(&plus, P0, "Etherium Cell"), 1);
    let minus = activate_ability(
        &s,
        &TEZZERET_THE_SCHEMER,
        "−2:",
        vec![Target::Object(giant)],
    );
    assert_eq!(
        (minus.power(giant), minus.toughness(giant)),
        (Some(4), Some(2)),
        "X is one artifact"
    );
}

/// Tezzeret the Schemer's emblem: at the beginning of combat on your turn,
/// target artifact you control becomes a 5/5 artifact creature.
#[test]
fn tezzeret_the_schemer_emblem_animates_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_THE_SCHEMER, SOL_RING])
        .counters(P0, &TEZZERET_THE_SCHEMER, CounterKind::Loyalty, 2)
        .build();
    let s = activate_ability(&s, &TEZZERET_THE_SCHEMER, "−7:", vec![]);
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = answer_targets(&s, vec![Target::Object(ring)]);
    assert!(s.is_creature(ring));
    assert_eq!((s.power(ring), s.toughness(ring)), (Some(5), Some(5)));
}

/// Tezzeret, Master of Metal: +1 digs for an artifact, -3 drains for the
/// artifacts you control, -8 steals artifacts and creatures.
#[test]
fn tezzeret_master_of_metal_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_MASTER_OF_METAL, SOL_RING])
        .battlefield(P1, &[HILL_GIANT, ARCANE_SIGNET, ISLAND])
        .library(P0, &[GRIZZLY_BEARS, ORNITHOPTER, FOREST])
        .counters(P0, &TEZZERET_MASTER_OF_METAL, CounterKind::Loyalty, 3)
        .build();
    let dig = activate_ability(&s, &TEZZERET_MASTER_OF_METAL, "+1:", vec![]);
    assert!(dig.find_in_hand(P0, &ORNITHOPTER).is_some());
    assert!(dig.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    let drain = activate_ability(
        &s,
        &TEZZERET_MASTER_OF_METAL,
        "−3:",
        vec![Target::Player(P1)],
    );
    assert_eq!(drain.player(P1).life, 19, "one artifact");
    let steal = activate_ability(
        &s,
        &TEZZERET_MASTER_OF_METAL,
        "−8:",
        vec![Target::Player(P1)],
    );
    assert!(steal.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(steal.find_on_battlefield(P0, &ARCANE_SIGNET).is_some());
    assert!(
        steal.find_on_battlefield(P1, &ISLAND).is_some(),
        "lands stay"
    );
}

// ----- Spells and permanents ----------------------------------------------------------

/// Tezzeret's Betrayal: destroy a creature, then you may search for
/// Tezzeret, Master of Metal.
#[test]
fn tezzerets_betrayal_destroys_and_fetches() {
    let s = Scenario::new()
        .hand(P0, &[TEZZERETS_BETRAYAL])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND, TEZZERET_MASTER_OF_METAL])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &TEZZERETS_BETRAYAL,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.pending.is_some(), "the optional search");
    let declined = option(&s, P0, 0);
    assert!(
        declined
            .find_in_hand(P0, &TEZZERET_MASTER_OF_METAL)
            .is_none()
    );
}

/// Tezzeret's Touch: the enchanted artifact is a 5/5 creature.
#[test]
fn tezzerets_touch_animates() {
    let s = Scenario::new()
        .hand(P0, &[TEZZERETS_TOUCH])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &TEZZERETS_TOUCH,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.is_creature(ring));
    assert_eq!((s.power(ring), s.toughness(ring)), (Some(5), Some(5)));
}

/// Hidden Stockpile: revolt makes a Servo at your end step.
#[test]
fn hidden_stockpile_revolt_makes_a_servo() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[HIDDEN_STOCKPILE, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let quiet = settle(&advance_until(&s, |s| s.turn.step == Step::End));
    assert_eq!(named_count(&quiet, P0, "Servo Token"), 0);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&advance_until(&s, |s| s.turn.step == Step::End));
    assert_eq!(named_count(&s, P0, "Servo Token"), 1);
}

/// Hidden Stockpile: {1}, sacrifice a creature: scry 1.
#[test]
fn hidden_stockpile_sacrifices_to_scry() {
    let s = Scenario::new()
        .battlefield(P0, &[HIDDEN_STOCKPILE, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield(P0, &HIDDEN_STOCKPILE).unwrap();
    let i = ability_index(&s, id, "Scry 1");
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let paid = activate(
        &s,
        P0,
        id,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = settle(&paid);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Maverick Thopterist: two Thopters when it enters.
#[test]
fn maverick_thopterist_makes_two_thopters() {
    let s = Scenario::new()
        .hand(P0, &[MAVERICK_THOPTERIST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &MAVERICK_THOPTERIST,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(named_count(&s, P0, "Thopter Token"), 2);
}

/// Oath of Ajani: a counter on each creature you control.
#[test]
fn oath_of_ajani_puts_counters() {
    let s = Scenario::new()
        .hand(P0, &[OATH_OF_AJANI])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &OATH_OF_AJANI,
        vec![],
        Payment::from_pool(),
    )));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(plus_one_counters(&s, bears), 1);
    assert_eq!(plus_one_counters(&s, giant), 0);
}

/// Oath of Ajani: planeswalker spells cost {1} less.
#[test]
fn oath_of_ajani_discounts_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[DOVIN_BAAN, GRIZZLY_BEARS])
        .battlefield(P0, &[OATH_OF_AJANI])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &DOVIN_BAAN, vec![], Payment::from_pool());
    assert!(!s.stack.is_empty(), "cast for {{1}}{{W}}{{U}}");
}

/// Outland Boar can't be blocked by creatures with power 2 or less.
#[test]
fn outland_boar_evades_small_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OUTLAND_BOAR])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let boar = s.find_on_battlefield(P0, &OUTLAND_BOAR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[boar], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(blocks_refused(&s, bears, boar));
    assert!(!blocks_refused(&s, giant, boar));
}

/// Renegade Rallier: with revolt, return a permanent card with mana value 2
/// or less from your graveyard to the battlefield.
#[test]
fn renegade_rallier_needs_revolt() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT, RENEGADE_RALLIER])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .graveyard(P0, &[SOL_RING])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = setup();
    let none = settle(&resolve_top(&cast(
        &s,
        P0,
        &RENEGADE_RALLIER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(none.find_on_battlefield(P0, &SOL_RING).is_none());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &RENEGADE_RALLIER,
        vec![],
        Payment::from_pool(),
    )));
    let s = answer_targets(&s, vec![Target::Object(ring)]);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Renegade Wheelsmith: when it becomes tapped, target creature can't block.
#[test]
fn renegade_wheelsmith_stops_a_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RENEGADE_WHEELSMITH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let smith = s.find_on_battlefield(P0, &RENEGADE_WHEELSMITH).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[smith], P1);
    let s = answer_targets(&s, vec![Target::Object(bears)]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(blocks_refused(&s, bears, smith));
}

/// Spire Patrol: taps a creature, which doesn't untap during its
/// controller's next untap step.
#[test]
fn spire_patrol_freezes_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[SPIRE_PATROL])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SPIRE_PATROL,
        vec![],
        Payment::from_pool(),
    )));
    let s = answer_targets(&s, vec![Target::Object(giant)]);
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number >= 2 && s.turn.step == Step::Draw);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.object(giant).unwrap().tapped, "stays tapped");
}

/// Weldfast Engineer: at the beginning of combat on your turn, target
/// artifact creature you control gets +2/+0.
#[test]
fn weldfast_engineer_pumps_an_artifact_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WELDFAST_ENGINEER, GRIZZLY_BEARS, ORNITHOPTER])
        .build();
    let orni = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = answer_targets(&s, vec![Target::Object(orni)]);
    assert_eq!(s.power(orni), Some(2));
    assert_eq!(s.power(bears), Some(2), "not an artifact");
}

/// Ajani's Aid: may search for Ajani, Valiant Protector.
#[test]
fn ajanis_aid_may_fetch_ajani() {
    let s = Scenario::new()
        .hand(P0, &[AJANIS_AID])
        .graveyard(P0, &[AJANI_VALIANT_PROTECTOR])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &AJANIS_AID,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_some());
    let declined = option(&s, P0, 0);
    assert!(
        declined
            .find_in_hand(P0, &AJANI_VALIANT_PROTECTOR)
            .is_none()
    );
}

/// Ajani's Aid: sacrifice it to prevent all combat damage a creature of
/// your choice would deal this turn.
#[test]
fn ajanis_aid_prevents_a_creatures_combat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AJANIS_AID])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_on_battlefield(P0, &AJANIS_AID).unwrap();
    let i = ability_index(&s, id, "Sacrifice this enchantment");
    let s = settle(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P0, vec![giant])
    } else {
        s
    };
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
}

/// Dark Intimations: each opponent sacrifices a creature or planeswalker
/// and discards a card; you return a creature or planeswalker card from your
/// graveyard to hand and draw.
#[test]
fn dark_intimations_edicts_discards_and_recurs() {
    let s = Scenario::new()
        .hand(P0, &[DARK_INTIMATIONS])
        .hand(P1, &[ISLAND])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &DARK_INTIMATIONS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.player(P1).hand.is_empty());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 2, "the creature and a drawn card");
}

/// Dark Intimations: from the graveyard, casting a Bolas planeswalker spell
/// exiles it, and that planeswalker enters with an additional loyalty
/// counter.
#[test]
fn dark_intimations_boosts_a_bolas_planeswalker() {
    let bolas =
        CardDefinition::planeswalker(OracleId::new("test-bolas"), "Test Bolas", "{0}", "Bolas", 3);
    let s = Scenario::new()
        .card_in_hand(P0, bolas)
        .graveyard(P0, &[DARK_INTIMATIONS])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-bolas"),
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DARK_INTIMATIONS).is_none());
    let pw = s
        .find_on_battlefield(P0, &OracleId::new("test-bolas"))
        .unwrap();
    assert_eq!(s.object(pw).unwrap().counter(&CounterKind::Loyalty), 4);
}

/// Dark Intimations stays in the graveyard for any other spell.
#[test]
fn dark_intimations_ignores_other_spells() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .graveyard(P0, &[DARK_INTIMATIONS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DARK_INTIMATIONS).is_some());
}

/// Ajani's Aid: the creature's combat damage is prevented to whatever it
/// would be dealt to, a blocker that entered after the ability resolved
/// included (rule 611.2c).
#[test]
fn ajanis_aid_prevents_damage_to_a_creature_that_arrives_later() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AJANIS_AID])
        .hand(P0, &[SPECTRAL_SAILOR])
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let id = s.find_on_battlefield(P0, &AJANIS_AID).unwrap();
    let i = ability_index(&s, id, "Sacrifice this enchantment");
    let s = settle(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P0, vec![giant])
    } else {
        s
    };
    // The active player gets priority after the ability resolves.
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &SPECTRAL_SAILOR,
        vec![],
        Payment::from_pool(),
    ));
    let sailor = s.find_on_battlefield(P0, &SPECTRAL_SAILOR).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
    let s = block(&s, P0, sailor, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.object(sailor).is_some(), "the Sailor took no damage");
}
