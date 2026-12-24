use crate::helpers::*;
use crate::ids::INFERNO_TITAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Inferno Titan: {R}: This creature gets +1/+0 until end of turn.
// Whenever this creature enters or attacks, it deals 3 damage divided as you choose among one, two, or three targets.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFERNO_TITAN,
        "Inferno Titan",
        "{4}{R}{R}",
        &["Giant"],
        6,
        6,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            // Rule 603.3d: the division is announced with the targets.
            vec![TargetSpec::any_target().divided_among_at_most(3, 3)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text("Whenever this creature enters or attacks, it deals 3 damage divided as you choose among one, two, or three targets."),
    )
}
