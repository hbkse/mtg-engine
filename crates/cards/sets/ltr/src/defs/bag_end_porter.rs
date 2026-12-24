use crate::helpers::*;
use crate::ids::BAG_END_PORTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};

// Bag End Porter: Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number of legendary creatures you control.
pub fn card() -> CardDefinition {
    let legends = || count(creatures_you_control().supertype(Supertype::Legendary));
    CardDefinition::creature(BAG_END_PORTER, "Bag End Porter", "{3}{G}", &["Dwarf"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                // Locked in as this resolves (608.2h).
                Effect::Pump {
                    what: Objects::This,
                    power: legends(),
                    toughness: legends(),
                },
            )
            .with_text("Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number of legendary creatures you control."),
        )
}
