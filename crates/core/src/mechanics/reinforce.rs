//! Reinforce (rule 702.77): "Reinforce N—[cost]" means "[Cost], Discard
//! this card: Put N +1/+1 counters on target creature" (702.77a). It
//! functions only while the card is in its owner's hand (702.77b), which
//! its discard cost already requires; it may be activated any time its
//! controller has priority.
//!
//! A builder over an activated ability. "Reinforce X—{X}{W}" counts the X
//! announced with the cost (107.3a, `Amount::X`).

use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::effect::{Amount, Effect, Objects};
use crate::mana::ManaCost;
use crate::object::CounterKind;
use crate::target::TargetSpec;

impl Ability {
    /// Reinforce N—[mana] (rule 702.77a); `n` is `Amount::Fixed(N)` or
    /// `Amount::X`.
    pub fn reinforce(n: Amount, cost: &str) -> Ability {
        let mana = ManaCost::parse(cost).expect("bad reinforce cost");
        let shown = match &n {
            Amount::Fixed(n) => n.to_string(),
            _ => "X".to_string(),
        };
        Ability::Activated(ActivatedAbility {
            text: Some(format!("Reinforce {shown}—{mana}")),
            ..ActivatedAbility::new(
                vec![Cost::Mana(mana), Cost::DiscardThis],
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: n,
                },
            )
        })
    }
}
