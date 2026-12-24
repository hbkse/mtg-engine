use crate::helpers::*;
use crate::ids::CULLING_RITUAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;

// Culling Ritual: Destroy each nonland permanent with mana value 2 or less. Add {B} or {G} for each permanent destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CULLING_RITUAL, "Culling Ritual", "{2}{B}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(nonland_permanent().max_mana_value(2)))
                .named("destroyed"),
            // Rule 608.2c: one mana of B or G for each permanent destroyed.
            Effect::ProduceMana {
                mana: ManaProduce::AnyCombination {
                    count: Amount::named("destroyed"),
                    options: vec![ManaType::Black, ManaType::Green],
                    colors_of: None,
                },
                restriction: None,
                rider: None,
                persistent: false,
            },
        ]),
    )
}
