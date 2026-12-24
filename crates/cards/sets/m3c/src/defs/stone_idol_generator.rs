use crate::helpers::*;
use crate::ids::STONE_IDOL_GENERATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Stone Idol Generator: Whenever a creature you control attacks, you get {E} (an energy counter).
// {T}, Pay six {E}: Create a 6/12 colorless Construct artifact creature token with trample. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STONE_IDOL_GENERATOR, "Stone Idol Generator", "{5}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control()),
                vec![],
                Effect::energy(PlayerRef::Controller, 1),
            )
            .with_text("Whenever a creature you control attacks, you get {E} (an energy counter)."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap, Cost::PayEnergy(6)],
                vec![],
                Effect::create_tokens(token("m3c", token_ids::CONSTRUCT_6_12_COLORLESS), 1),
            )
            .with_text("{T}, Pay six {E}: Create a 6/12 colorless Construct artifact creature token with trample. Activate only as a sorcery."),
        )
}
