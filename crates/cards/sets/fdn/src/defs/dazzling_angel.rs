use crate::helpers::*;
use crate::ids::DAZZLING_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dazzling Angel: Flying. Whenever another creature you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAZZLING_ANGEL, "Dazzling Angel", "{2}{W}", &["Angel"], 2, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(another_creature_enters(), vec![], Effect::gain_life(1))
                .with_text("Whenever another creature you control enters, you gain 1 life."),
        )
}
