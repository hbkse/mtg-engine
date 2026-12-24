use crate::helpers::*;
use crate::ids::STORMSCALE_ANARCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Stormscale Anarch: {2}{R}, Discard a card at random: This creature deals 2 damage to any target. If the discarded card was multicolored, this creature deals 4 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMSCALE_ANARCH,
        "Stormscale Anarch",
        "{2}{R}{R}",
        &["Lizard", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::DiscardAtRandom],
            vec![TargetSpec::any_target()],
            Effect::if_else(
                // The card discarded to pay the cost.
                Condition::Matches {
                    what: Objects::PaidForCost,
                    filter: ObjectFilter::in_zone(FilterZone::Any).multicolored(),
                },
                Effect::damage(4, 0),
                Effect::damage(2, 0),
            ),
        )
        .with_text("{2}{R}, Discard a card at random: This creature deals 2 damage to any target. If the discarded card was multicolored, this creature deals 4 damage instead."),
    )
}
