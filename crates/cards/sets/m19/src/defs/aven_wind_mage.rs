use crate::helpers::*;
use crate::ids::AVEN_WIND_MAGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Aven Wind Mage: Flying
// Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AVEN_WIND_MAGE, "Aven Wind Mage", "{2}{U}", &["Bird", "Wizard"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(you_cast_instant_or_sorcery(), vec![], Effect::pump_self(1, 1))
                .with_text("Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn."),
        )
}
