use crate::helpers::*;
use crate::ids::ARTIFIST_ACUMEN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Artifist Acumen: Creatures you control gain first strike until end of turn. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARTIFIST_ACUMEN, "Artifist Acumen", "{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), FirstStrike),
            Effect::draw(1),
        ]),
    )
}
