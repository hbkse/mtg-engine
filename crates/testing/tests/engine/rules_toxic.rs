//! Toxic (rule 702.164): a static ability "toxic N" (702.164a); a
//! creature's total toxic value is the sum of its toxic abilities' N
//! (702.164b); its combat damage to a player also gives that player that
//! many poison counters (702.164c, 120.3g), on top of the damage's other
//! results.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A creature with these toxic abilities.
fn toxic_creature(name: &str, power: i32, toughness: i32, toxic: &[u32]) -> CardDefinition {
    let mut card = CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Test"],
        power,
        toughness,
    );
    for n in toxic {
        card = card.with_ability(Ability::toxic(*n));
    }
    card
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name).unwrap()
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn after_combat(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::EndOfCombat)
}

/// Rules 702.164c / 120.3g: combat damage to a player from a creature with
/// toxic 2 is life loss as usual and two poison counters as well.
#[test]
fn combat_damage_to_a_player_gives_poison_counters_too() {
    let s = Scenario::new()
        .permanent(P0, toxic_creature("Stinger", 3, 3, &[2]))
        .build();
    let stinger = named(&s, P0, "Stinger");
    let s = attack(&to_attackers(&s), P0, &[stinger], P1);
    let s = after_combat(&s);
    assert_eq!(s.player(P1).life, 17, "the damage's other results");
    assert_eq!(s.player(P1).poison(), 2, "toxic 2");
}

/// Rule 702.164c: only combat damage to a player: a blocked creature with
/// toxic deals ordinary damage to the blocker (no counters), and nobody
/// gets poison counters.
#[test]
fn damage_to_a_creature_gives_no_poison_counters() {
    let s = Scenario::new()
        .permanent(P0, toxic_creature("Stinger", 3, 3, &[2]))
        .battlefield(P1, &[GIANT_SPIDER])
        .build();
    let stinger = named(&s, P0, "Stinger");
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let s = attack(&to_attackers(&s), P0, &[stinger], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, spider, stinger);
    let s = after_combat(&s);
    assert_eq!(s.player(P1).poison(), 0);
    assert_eq!(s.player(P0).poison(), 0);
    let spider = s.object(spider).unwrap();
    assert_eq!(spider.damage, 3, "ordinary damage");
    assert_eq!(spider.counter(&CounterKind::MinusOneMinusOne), 0);
}

/// Rule 702.164c: noncombat damage from a creature with toxic gives no
/// poison counters.
#[test]
fn noncombat_damage_gives_no_poison_counters() {
    let pinger = toxic_creature("Pinger", 1, 1, &[3]).with_ability(Ability::activated(
        vec![],
        vec![TargetSpec::player()],
        Effect::damage(1, 0),
    ));
    let s = Scenario::new().permanent(P0, pinger).build();
    let pinger = named(&s, P0, "Pinger");
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, pinger, 1)
            .targets(vec![Target::Player(P1)])
            .build(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P1).poison(), 0);
}

/// Rule 702.164b: toxic abilities add up, granted ones included (a static
/// ability granting toxic 2 to a creature with toxic 1: total 3), and the
/// total is what its combat damage gives.
#[test]
fn toxic_abilities_add_up_to_the_total_toxic_value() {
    let anthem =
        CardDefinition::enchantment(OracleId::new("test-toxic-anthem"), "Toxic Anthem", "{0}")
            .with_ability(Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::creature().you_control(),
                ability: Box::new(Ability::toxic(2)),
            }));
    let s = Scenario::new()
        .permanent(P0, toxic_creature("Stinger", 1, 1, &[1]))
        .permanent(P0, anthem)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let stinger = named(&s, P0, "Stinger");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let total = |s: &GameState, id: ObjectId| {
        s.evaluate_amount(
            &Amount::Quantity {
                of: Objects::This,
                what: Quantity::TotalToxicValue,
            },
            P0,
            Some(id),
        )
    };
    assert_eq!(total(&s, stinger), 3);
    assert_eq!(total(&s, bear), 2, "granted toxic alone");
    let s = attack(&to_attackers(&s), P0, &[stinger, bear], P1);
    let s = after_combat(&s);
    assert_eq!(s.player(P1).poison(), 5);
    assert_eq!(s.player(P1).life, 17);
}

/// Rule 702.164b: "with toxic" is a total toxic value of 1 or more; a
/// creature that loses all its abilities has none.
#[test]
fn with_toxic_means_a_total_toxic_value_of_at_least_one() {
    let s = Scenario::new()
        .permanent(P0, toxic_creature("Stinger", 1, 1, &[1]))
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let stinger = named(&s, P0, "Stinger");
    let with_toxic = ObjectFilter::creature().with_toxic();
    assert_eq!(s.objects_matching(&with_toxic, P0, None), vec![stinger]);
    let blank = CardDefinition::enchantment(OracleId::new("test-blank"), "Blank", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            },
        }));
    let s = Scenario::new().permanent(P1, blank).add_to(&s);
    assert!(s.objects_matching(&with_toxic, P0, None).is_empty());
}

/// Rules 615.6 / 702.164c: combat damage that's prevented isn't dealt, so
/// it gives no poison counters.
#[test]
fn prevented_combat_damage_gives_no_poison_counters() {
    let s = Scenario::new()
        .permanent(P0, toxic_creature("Stinger", 3, 3, &[2]))
        .battlefield(P0, &[PLAINS])
        .hand(P0, &[HOLY_DAY])
        .build();
    let stinger = named(&s, P0, "Stinger");
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(&s, P0, &HOLY_DAY, vec![], Payment::tap(&plains)));
    let s = attack(&to_attackers(&s), P0, &[stinger], P1);
    let s = after_combat(&s);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P1).poison(), 0);
}
