use crate::helpers::*;
use crate::ids::GRUUL_BEASTMASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Gruul Beastmaster: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
// Whenever this creature attacks, another target creature you control gets +X/+0 until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRUUL_BEASTMASTER, "Gruul Beastmaster", "{3}{G}", &["Human", "Shaman"], 2, 2)
        .with_ability(Ability::riot())
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_attacks(),
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Quantity { of: Objects::This, what: Quantity::Power },
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("Whenever this creature attacks, another target creature you control gets +X/+0 until end of turn, where X is this creature's power."),
        )
}
