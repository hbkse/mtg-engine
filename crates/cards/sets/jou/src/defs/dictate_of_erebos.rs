use crate::helpers::*;
use crate::ids::DICTATE_OF_EREBOS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dictate of Erebos: Flash
// Whenever a creature you control dies, each opponent sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DICTATE_OF_EREBOS, "Dictate of Erebos", "{3}{B}{B}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control()),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature you control dies, each opponent sacrifices a creature of their choice."),
        )
}
