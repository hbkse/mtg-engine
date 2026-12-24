//! Freerunning (rule 702.173): an alternative cost available once an
//! Assassin creature you controlled dealt combat damage to a player this
//! turn.

use crate::common::*;
use mtg_engine::ability::KeywordAbility;
use mtg_engine::*;

fn creature(id: &str, name: &str, types: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(id), name, "{1}", types, 2, 2)
}

fn assassin() -> CardDefinition {
    creature("test-assassin", "Killer", &["Human", "Assassin"])
}

/// A {5} creature with "Freerunning {R}".
fn ambusher() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-ambusher"),
        "Ambusher",
        "{5}",
        &["Human", "Assassin"],
        1,
        1,
    )
    .with_ability(Ability::freerunning("{R}"))
}

fn freerunning(instance: Option<usize>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Freerunning),
        alternative_instance: instance,
        ..Payment::from_pool()
    }
}

/// `attacker` (and `others` staying home) attacks P1 unblocked; the state in
/// the postcombat main phase, `card` in P0's hand, with `mana` in the pool.
fn after_combat(
    attacker: CardDefinition,
    others: Vec<CardDefinition>,
    card: CardDefinition,
    mana: &[ManaType],
) -> GameState {
    let name = attacker.name.clone();
    let mut scenario = Scenario::new()
        .permanent(P0, attacker)
        .card_in_hand(P0, card)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    for other in others {
        scenario = scenario.permanent(P0, other);
    }
    let s = at_declare_attackers(&scenario.build());
    let a = s.find_on_battlefield_named(P0, &name).unwrap();
    let s = attack(&s, P0, &[a], P1);
    let mut s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18);
    for m in mana {
        s.players[0].mana_pool.add(*m, 1);
    }
    s
}

fn cast(s: &GameState, name: &str, p: Payment) -> Result<GameState, InvalidAction> {
    cast_from(s, P0, s.find_in_hand_named(P0, name).unwrap(), vec![], p)
}

fn offers(s: &GameState, name: &str) -> Vec<queries::KeywordCostOption> {
    let id = s.find_in_hand_named(P0, name).unwrap();
    queries::cast_info(s, id, false)
        .unwrap()
        .keyword_costs
        .into_iter()
        .filter(|k| k.alternative == AlternativeCost::Freerunning)
        .collect()
}

/// Rule 702.173a: an Assassin you controlled dealt combat damage to a
/// player this turn: the freerunning cost may be paid.
#[test]
fn rule_702_173a_freerunning_after_an_assassin_dealt_combat_damage() {
    let s = after_combat(assassin(), vec![], ambusher(), &[ManaType::Red]);
    let id = s.find_in_hand_named(P0, "Ambusher").unwrap();
    assert!(queries::can_cast(&s, id, false, None));
    let offer = &offers(&s, "Ambusher")[0];
    assert_eq!(offer.keyword, "Freerunning");
    assert_eq!(offer.cost, "{R}");
    let s = resolve_top(&cast(&s, "Ambusher", freerunning(None)).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Ambusher").is_some());
}

/// Rule 702.173a: no combat damage, or damage by a creature that isn't an
/// Assassin, doesn't allow it.
#[test]
fn rule_702_173a_no_freerunning_without_an_assassins_damage() {
    let s = after_combat(
        creature("test-bear", "Bear", &["Bear"]),
        vec![assassin()],
        ambusher(),
        &[ManaType::Red],
    );
    assert!(offers(&s, "Ambusher").is_empty());
    assert!(cast(&s, "Ambusher", freerunning(None)).is_err());
    let mut s = Scenario::new()
        .permanent(P0, assassin())
        .card_in_hand(P0, ambusher())
        .build();
    s.players[0].mana_pool.add(ManaType::Red, 1);
    assert!(cast(&s, "Ambusher", freerunning(None)).is_err());
}

/// Rule 118.9a: it changes only the cost: a creature spell still waits for
/// its caster's main phase.
#[test]
fn rule_118_9a_freerunning_doesnt_change_the_timing() {
    let s = after_combat(assassin(), vec![], ambusher(), &[]);
    let mut s = advance_until(&s, |s| s.turn.step == Step::End);
    s.players[0].mana_pool.add(ManaType::Red, 1);
    assert!(cast(&s, "Ambusher", freerunning(None)).is_err());
}

/// Rules 610.5 / 118.9a: "Assassin spells you cast have freerunning {B}{B}":
/// a spell without it gains it, and one with its own is cast for either.
#[test]
fn rule_610_5_a_granted_freerunning_beside_the_spells_own() {
    let leader = || {
        creature("test-leader", "Leader", &["Human"]).with_ability(Ability::Static(
            StaticAbility::SpellsYouCastHave {
                spells: ObjectFilter::spell().subtype("Assassin"),
                ability: Box::new(Ability::freerunning("{B}{B}")),
            },
        ))
    };
    let black = [ManaType::Black, ManaType::Black];
    let mut plain = ambusher();
    plain.abilities.clear();
    let s = after_combat(assassin(), vec![leader()], plain, &black);
    assert_eq!(offers(&s, "Ambusher").len(), 1);
    assert!(cast(&s, "Ambusher", freerunning(None)).is_ok());

    let s = after_combat(assassin(), vec![leader()], ambusher(), &black);
    let costs: Vec<_> = offers(&s, "Ambusher")
        .into_iter()
        .map(|o| (o.cost, o.instance))
        .collect();
    assert_eq!(
        costs,
        [
            ("{R}".to_string(), Some(0)),
            ("{B}{B}".to_string(), Some(1))
        ]
    );
    assert!(cast(&s, "Ambusher", freerunning(Some(0))).is_err());
    assert!(cast(&s, "Ambusher", freerunning(Some(1))).is_ok());
    assert!(queries::can_cast(
        &s,
        s.find_in_hand_named(P0, "Ambusher").unwrap(),
        false,
        None
    ));

    let s = after_combat(
        assassin(),
        vec![leader()],
        CardDefinition::creature(OracleId::new("test-elf"), "Elf", "{5}", &["Elf"], 1, 1),
        &black,
    );
    assert!(offers(&s, "Elf").is_empty());
}

/// Rules 702.173a / 118.9: a freerunning cost that isn't mana, and an {X}
/// in one; "if this spell's freerunning cost was paid".
#[test]
fn rule_702_173a_other_costs_and_x() {
    let mut card = CardDefinition::sorcery(OracleId::new("test-raid"), "Raid", "{2}{R}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(1),
        },
    );
    card.abilities
        .push(Ability::freerunning_with("", vec![Cost::PayLife(3)]));
    let s = after_combat(assassin(), vec![], card, &[]);
    let offer = &offers(&s, "Raid")[0];
    assert_eq!(offer.cost, "Pay 3 life");
    let s = cast(&s, "Raid", freerunning(None)).unwrap();
    assert_eq!(s.player(P0).life, 17);

    let paid = Effect::when(
        Condition::freerunning_cost_paid(),
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::X,
        },
    );
    let mut card =
        CardDefinition::sorcery(OracleId::new("test-raid-x"), "Raid X", "{2}").spell(vec![], paid);
    card.abilities.push(Ability::freerunning("{X}{R}"));
    let s = after_combat(assassin(), vec![], card, &[ManaType::Red; 4]);
    let id = s.find_in_hand_named(P0, "Raid X").unwrap();
    assert!(queries::cast_info(&s, id, false).unwrap().has_x);
    let for_mana = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(for_mana.player(P0).life, 20);
    let cast = act(
        &s,
        GameAction::cast(P0, id)
            .x(3)
            .payment(freerunning(None))
            .build(),
    );
    assert!(cast.player(P0).mana_pool.units.is_empty());
    assert_eq!(resolve_top(&cast).player(P0).life, 23);
}

/// "A spell that has freerunning" (rule 702.1), and a round trip of the
/// ability and the cost through a saved state.
#[test]
fn freerunning_is_a_keyword_a_filter_can_ask_for() {
    let s = after_combat(assassin(), vec![], ambusher(), &[ManaType::Red]);
    assert!(KeywordAbility::Freerunning.is(&Ability::freerunning("{R}")));
    assert!(!KeywordAbility::Freerunning.is(&Ability::prowl("{R}")));
    let s = resolve_top(&cast(&s, "Ambusher", freerunning(None)).unwrap());
    let back: GameState = serde_json::from_value(serde_json::to_value(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}
