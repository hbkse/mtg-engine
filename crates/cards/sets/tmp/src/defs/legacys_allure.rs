use crate::helpers::*;
use crate::ids::LEGACYS_ALLURE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Legacy's Allure: At the beginning of your upkeep, you may put a treasure counter on this enchantment.
// Sacrifice this enchantment: Gain control of target creature with power less than or equal to the number of treasure counters on this enchantment. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEGACYS_ALLURE, "Legacy's Allure", "{U}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("treasure"), 1)),
                },
            )
            .with_text("At the beginning of your upkeep, you may put a treasure counter on this enchantment."),
        )
        // Rules 601.2c and 608.2b: its counters, as it last existed when the cost has
        // been paid.
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::creature().max_power_amount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("treasure")),
                    }),
                )],
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            )
            .with_text("Sacrifice this enchantment: Gain control of target creature with power less than or equal to the number of treasure counters on this enchantment."),
        )
}
