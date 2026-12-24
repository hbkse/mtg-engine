use crate::helpers::*;
use crate::ids::ROSETHORN_ACOLYTE_SEASONAL_RITUAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Rosethorn Acolyte: {T}: Add one mana of any color.
// // Seasonal Ritual: Add one mana of any color. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROSETHORN_ACOLYTE_SEASONAL_RITUAL,
        "Rosethorn Acolyte",
        "{2}{G}",
        &["Elf", "Druid"],
        2,
        3,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    .with_adventure(
        CardDefinition::sorcery(ROSETHORN_ACOLYTE_SEASONAL_RITUAL, "Seasonal Ritual", "{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
            ),
    )
}
