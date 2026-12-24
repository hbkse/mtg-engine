//! Myriad (rule 702.116): "Whenever this creature attacks, for each opponent
//! other than defending player, you may create a token copy ...": in a
//! two-player game it triggers and makes nothing.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Test Legion" 2/2 with `n` instances of myriad.
fn legion(n: usize) -> CardDefinition {
    (0..n).fold(
        CardDefinition::creature(
            OracleId::new("test-legion"),
            "Test Legion",
            "{W}",
            &["Soldier"],
            2,
            2,
        ),
        |card, _| card.with_ability(Ability::myriad()),
    )
}

/// Rules 702.116a / 508.5: the only opponent is the defending player, so
/// the ability uses the stack and nothing is asked or made. 702.116b: each
/// instance triggers separately.
#[test]
fn rule_702_116a_myriad_triggers_and_makes_no_token_against_one_opponent() {
    for instances in [1, 2] {
        let s = Scenario::new().permanent(P0, legion(instances)).build();
        let me = s.find_on_battlefield_named(P0, "Test Legion").unwrap();
        let mut s = attack(&to_declare_attackers(&s), P0, &[me], P1);
        assert_eq!(s.stack.len(), instances);
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        assert!(s.pending.is_none());
        assert_eq!(s.battlefield.len(), 1);
    }
}

/// Myriad given to a creature by an effect or a static ability triggers as
/// its own would.
#[test]
fn rule_702_116a_myriad_can_be_granted() {
    let banner = CardDefinition::enchantment(OracleId::new("test-banner"), "Test Banner", "{W}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control(),
            ability: Box::new(Ability::myriad()),
        }));
    let s = Scenario::new()
        .permanent(P0, banner)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert_eq!(s.stack.len(), 1);
}
