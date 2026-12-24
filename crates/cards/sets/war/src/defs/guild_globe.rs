use crate::helpers::*;
use crate::ids::GUILD_GLOBE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Guild Globe: When this artifact enters, draw a card.
// {2}, {T}, Sacrifice this artifact: Add two mana of different colors.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GUILD_GLOBE, "Guild Globe", "{2}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(mana_ability(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::DifferentColors {
                options: all_colors(),
                counts: vec![1, 1],
            }),
        ))
}
