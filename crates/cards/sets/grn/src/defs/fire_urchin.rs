use crate::helpers::*;
use crate::ids::FIRE_URCHIN;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fire Urchin: Trample
// Whenever you cast an instant or sorcery spell, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIRE_URCHIN, "Fire Urchin", "{1}{R}", &["Elemental"], 1, 3)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::pump_self(1, 0),
            )
            .with_text("Whenever you cast an instant or sorcery spell, this creature gets +1/+0 until end of turn."),
        )
}
