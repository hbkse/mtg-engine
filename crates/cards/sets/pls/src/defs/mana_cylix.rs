use crate::helpers::*;
use crate::ids::MANA_CYLIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mana Cylix: {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MANA_CYLIX, "Mana Cylix", "{1}").with_ability(
        mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: all_colors().to_vec(),
                    count: 1,
                },
                restriction: None,
                rider: None,
                persistent: false,
            },
        )
        .with_text("{1}, {T}: Add one mana of any color."),
    )
}
