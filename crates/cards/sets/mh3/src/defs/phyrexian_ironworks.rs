use crate::helpers::*;
use crate::ids::PHYREXIAN_IRONWORKS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Phyrexian Ironworks: Whenever you attack, you get {E} (an energy counter).
// {T}, Pay {E}{E}{E}: Create a 3/3 colorless Phyrexian Golem artifact creature token. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHYREXIAN_IRONWORKS, "Phyrexian Ironworks", "{2}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::energy(PlayerRef::Controller, 1),
            )
            .with_text("Whenever you attack, you get {E} (an energy counter)."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap, Cost::PayEnergy(3)],
                vec![],
                Effect::create_tokens(token("mh3", token_ids::PHYREXIAN_GOLEM), 1),
            )
            .with_text("{T}, Pay {E}{E}{E}: Create a 3/3 colorless Phyrexian Golem artifact creature token. Activate only as a sorcery."),
        )
}
