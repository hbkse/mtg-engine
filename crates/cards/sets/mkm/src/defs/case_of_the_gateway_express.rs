use crate::helpers::*;
use crate::ids::CASE_OF_THE_GATEWAY_EXPRESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{EventRole, TargetSpec};

// Case of the Gateway Express: When this Case enters, choose target creature you don't control. Each creature you control deals 1 damage to that creature.
// To solve — Three or more creatures attacked this turn. (If unsolved, solve at the beginning of your end step.)
// Solved — Creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::case(CASE_OF_THE_GATEWAY_EXPRESS, "Case of the Gateway Express", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                // Each creature is the source of its own 1 damage.
                Effect::DealDamage {
                    from: Objects::Matching(creatures_you_control()),
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("When this Case enters, choose target creature you don't control. Each creature you control deals 1 damage to that creature."),
        )
        // Rules 508.1 / 400.7: each creature declared as an attacker this
        // turn, once however many times it attacked.
        .to_solve(
            "Three or more creatures attacked this turn.",
            Condition::AmountAtLeast {
                amount: Amount::CountDistinct {
                    event: EventFilter::new(EventKind::Attacked),
                    window: Window::ThisTurn,
                    role: EventRole::Object,
                },
                n: 3,
            },
        )
        .solved(Ability::anthem(creatures_you_control(), 1, 0))
}
