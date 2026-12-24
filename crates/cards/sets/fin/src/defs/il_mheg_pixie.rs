use crate::ids::IL_MHEG_PIXIE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Il Mheg Pixie: Flying
// Whenever this creature attacks, surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IL_MHEG_PIXIE, "Il Mheg Pixie", "{1}{U}", &["Faerie"], 2, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_attacks(Effect::surveil(1))
                .with_text("Whenever this creature attacks, surveil 1."),
        )
}
