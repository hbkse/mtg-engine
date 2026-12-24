use crate::helpers::*;
use crate::ids::REHEARSED_DEBATER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rehearsed Debater: Vigilance
// Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REHEARSED_DEBATER, "Rehearsed Debater", "{2}{W}", &["Djinn", "Bard"], 3, 3)
        .with_keywords(&[Vigilance])
        .with_ability(
            Ability::triggered(repartee(), vec![], Effect::pump_self(1, 1))
                .with_text("Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this creature gets +1/+1 until end of turn."),
        )
}
