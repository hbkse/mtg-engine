use crate::helpers::*;
use crate::ids::INFORMED_INKWRIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Informed Inkwright: Vigilance
// Repartee — Whenever you cast an instant or sorcery spell that targets a creature, create a 1/1 white and black Inkling creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INFORMED_INKWRIGHT, "Informed Inkwright", "{1}{W}", &["Human", "Wizard"], 2, 2)
        .with_keywords(&[Vigilance])
        .with_ability(
            Ability::triggered(repartee(), vec![], Effect::create_tokens(token("sos", token_ids::INKLING_1_1_WHITE_BLACK), 1))
                .with_text("Repartee — Whenever you cast an instant or sorcery spell that targets a creature, create a 1/1 white and black Inkling creature token with flying."),
        )
}
