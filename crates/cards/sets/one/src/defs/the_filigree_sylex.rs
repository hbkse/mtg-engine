use crate::helpers::*;
use crate::ids::THE_FILIGREE_SYLEX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Filigree Sylex: {T}: Put an oil counter on The Filigree Sylex.
// {T}, Sacrifice The Filigree Sylex: Destroy each nonland permanent with mana value equal to the number of oil counters on The Filigree Sylex.
// {T}, Remove ten oil counters from among permanents you control and sacrifice The Filigree Sylex: It deals 10 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_FILIGREE_SYLEX, "The Filigree Sylex", "{2}")
        .legendary()
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                put_counters(Objects::This, oil(), 1),
            )
            .with_text("{T}: Put an oil counter on The Filigree Sylex."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                // Its oil counters as it last existed (608.2h).
                Effect::Destroy(Objects::Matching(nonland_permanent().mana_value_amount(
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(oil()),
                    },
                ))),
            )
            .with_text("{T}, Sacrifice The Filigree Sylex: Destroy each nonland permanent with mana value equal to the number of oil counters on The Filigree Sylex."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::remove_counters_from(ObjectFilter::permanent().you_control(), oil(), 10),
                    Cost::SacrificeThis,
                ],
                vec![TargetSpec::any_target()],
                Effect::damage(10, 0),
            )
            .with_text("{T}, Remove ten oil counters from among permanents you control and sacrifice The Filigree Sylex: It deals 10 damage to any target."),
        )
}
