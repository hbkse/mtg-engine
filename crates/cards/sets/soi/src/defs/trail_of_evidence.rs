use crate::helpers::*;
use crate::ids::TRAIL_OF_EVIDENCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Trail of Evidence: Whenever you cast an instant or sorcery spell, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRAIL_OF_EVIDENCE, "Trail of Evidence", "{2}{U}").with_ability(
        Ability::triggered(you_cast_instant_or_sorcery(), vec![], Effect::investigate())
            .with_text("Whenever you cast an instant or sorcery spell, investigate."),
    )
}
