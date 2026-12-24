use crate::helpers::*;
use crate::ids::MANAMORPHOSE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Manamorphose: Add two mana in any combination of colors.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MANAMORPHOSE, "Manamorphose", "{1}{R/G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::produce(ManaProduce::AnyCombination {
                count: Amount::Fixed(2),
                options: all_colors(),
                colors_of: None,
            }),
            Effect::draw(1),
        ]),
    )
}
