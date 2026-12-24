use crate::helpers::*;
use crate::ids::ERRATIC_APPARITION;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Erratic Apparition: Flying, vigilance
// Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ERRATIC_APPARITION, "Erratic Apparition", "{2}{U}", &["Spirit"], 1, 3)
        .with_keywords(&[Flying, Vigilance])
        .with_ability(
            Ability::triggered(eerie(), vec![], Effect::pump_self(1, 1))
                .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this creature gets +1/+1 until end of turn."),
        )
}
