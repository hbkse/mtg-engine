use crate::helpers::*;
use crate::ids::AFTERLIFE_INSURANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Afterlife Insurance: Creatures you control gain afterlife 1 until end of turn. Draw a card. (When a creature with afterlife 1 dies, create a 1/1 white and black Spirit creature token with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(AFTERLIFE_INSURANCE, "Afterlife Insurance", "{1}{W/B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_ability(
                Objects::Matching(creatures_you_control()),
                Ability::afterlife(1),
            ),
            Effect::draw(1),
        ]),
    )
}
