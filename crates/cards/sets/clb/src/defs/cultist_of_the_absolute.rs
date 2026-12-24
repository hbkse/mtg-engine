use crate::helpers::*;
use crate::ids::CULTIST_OF_THE_ABSOLUTE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cultist of the Absolute: Commander creatures you own get +3/+3 and have flying, deathtouch, "Ward—Pay 3 life," and "At the beginning of your upkeep, sacrifice a creature."
pub fn card() -> CardDefinition {
    background(CULTIST_OF_THE_ABSOLUTE, "Cultist of the Absolute", "{B}")
        .with_ability(Ability::anthem(commander_creatures_you_own(), 3, 3))
        .with_ability(Ability::grant(
            commander_creatures_you_own(),
            Keyword::Flying,
        ))
        .with_ability(Ability::grant(
            commander_creatures_you_own(),
            Keyword::Deathtouch,
        ))
        .with_ability(commander_creatures_have(Ability::ward("", 3)))
        .with_ability(commander_creatures_have(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice a creature."),
        ))
}
