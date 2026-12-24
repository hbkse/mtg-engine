use crate::helpers::*;
use crate::ids::SARAH_JANE_SMITH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sarah Jane Smith: Whenever you cast a historic spell, investigate. This ability triggers only once each turn. (Artifacts, legendaries, and Sagas are historic. To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SARAH_JANE_SMITH, "Sarah Jane Smith", "{1}{W}", &["Human", "Detective"], 2, 1)
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(historic_spell_cast(), vec![], Effect::investigate())
            .with_text("Whenever you cast a historic spell, investigate. This ability triggers only once each turn."),
    )
    .with_keywords(&[Keyword::DoctorsCompanion])
}
