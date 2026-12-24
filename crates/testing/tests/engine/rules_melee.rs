//! Melee (rule 702.121): "Whenever this creature attacks, it gets +1/+1
//! until end of turn for each opponent you attacked with a creature this
//! combat."

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

const P2: PlayerId = PlayerId(2);

/// "Test Brawler" 2/2 with `n` instances of melee.
fn brawler(n: usize) -> CardDefinition {
    let card = CardDefinition::creature(
        OracleId::new("test-brawler"),
        "Test Brawler",
        "{R}",
        &["Human"],
        2,
        2,
    );
    (0..n).fold(card, |card, _| card.with_ability(Ability::melee()))
}

fn walker() -> CardDefinition {
    CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{3}",
        "Test",
        3,
    )
}

/// P0 attacks with these creatures, and what triggers resolves.
fn attack_with(s: &GameState, attacks: &[(ObjectId, AttackTarget)]) -> GameState {
    let attacks = attacks
        .iter()
        .map(|(attacker, target)| AttackDeclaration {
            attacker: *attacker,
            target: *target,
        })
        .collect();
    let action = GameAction::declare_attackers(P0, attacks).build();
    let mut s = apply(&to_declare_attackers(s), action, &ApplyFlags::NONE).unwrap();
    assert!(!s.stack.is_empty(), "melee triggers whatever it attacks");
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn size(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Rule 702.121a: +1/+1 for the one opponent attacked, however many
/// creatures attacked them. 702.121b: each instance triggers separately.
#[test]
fn rule_702_121a_the_opponent_you_attacked() {
    for instances in [1, 2] {
        let s = Scenario::new()
            .permanent(P0, brawler(instances))
            .battlefield(P0, &[BEAR_CUB])
            .build();
        let me = s.find_on_battlefield_named(P0, "Test Brawler").unwrap();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let player = AttackTarget::Player(P1);
        let s = attack_with(&s, &[(me, player), (bear, player)]);
        let n = instances as i32;
        assert_eq!(size(&s, me), (2 + n, 2 + n));
        assert_eq!(size(&s, bear), (2, 2));
    }
}

/// Rule 702.121a: a planeswalker isn't an opponent, but another creature
/// attacking its controller counts.
#[test]
fn rule_702_121a_a_planeswalker_doesnt_count() {
    for with_bear in [false, true] {
        let s = Scenario::new()
            .permanent(P0, brawler(1))
            .battlefield(P0, &[BEAR_CUB])
            .permanent(P1, walker())
            .build();
        let me = s.find_on_battlefield_named(P0, "Test Brawler").unwrap();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let walker = s.find_on_battlefield_named(P1, "Test Walker").unwrap();
        let mut attacks = vec![(me, AttackTarget::Planeswalker(walker))];
        if with_bear {
            attacks.push((bear, AttackTarget::Player(P1)));
        }
        let s = attack_with(&s, &attacks);
        let n = i32::from(with_bear);
        assert_eq!(size(&s, me), (2 + n, 2 + n));
    }
}

/// Rule 702.121a: each opponent attacked is counted.
#[test]
fn rule_702_121a_each_opponent() {
    let s = Scenario::new()
        .players(3)
        .permanent(P0, brawler(1))
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Brawler").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let attacks = [
        (me, AttackTarget::Player(P1)),
        (bear, AttackTarget::Player(P2)),
    ];
    assert_eq!(size(&attack_with(&s, &attacks), me), (4, 4));
}

/// Rules 604.1 / 613.1f: a creature given melee by a static ability has it.
#[test]
fn rule_702_121a_melee_can_be_granted() {
    let banner = CardDefinition::enchantment(OracleId::new("test-banner"), "Test Banner", "{W}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control(),
            ability: Box::new(Ability::melee()),
        }));
    let s = Scenario::new()
        .permanent(P0, banner)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[(bear, AttackTarget::Player(P1))]);
    assert_eq!(size(&s, bear), (3, 3));
}
