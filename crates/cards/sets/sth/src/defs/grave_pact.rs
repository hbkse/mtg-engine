use crate::helpers::*;
use crate::ids::GRAVE_PACT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Grave Pact: Whenever a creature you control dies, each other player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRAVE_PACT, "Grave Pact", "{1}{B}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control()),
            vec![],
            // "Each other player": every player but you (rule 102.3).
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature you control dies, each other player sacrifices a creature of their choice."),
    )
}
