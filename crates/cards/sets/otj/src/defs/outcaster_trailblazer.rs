use crate::helpers::*;
use crate::ids::OUTCASTER_TRAILBLAZER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Outcaster Trailblazer: When this creature enters, add one mana of any color.
// Whenever another creature you control with power 4 or greater enters, draw a card.
// Plot {2}{G} (You may pay {2}{G} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OUTCASTER_TRAILBLAZER,
        "Outcaster Trailblazer",
        "{2}{G}",
        &["Human", "Druid"],
        4,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        }))
        .with_text("When this creature enters, add one mana of any color."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other().min_power(4)),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever another creature you control with power 4 or greater enters, draw a card.",
        ),
    )
    .with_ability(Ability::plot("{2}{G}"))
}
