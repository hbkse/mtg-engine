use crate::helpers::*;
use crate::ids::KWIA_VIGORBLOOM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kwia Vigorbloom: Flying, vigilance, lifelink, ward {2} Whenever you gain life, create a colorless artifact token named Lotus with "{T}, Sacrifice this token: Add three mana of any one color." This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KWIA_VIGORBLOOM,
        "Kwia Vigorbloom",
        "{3}{G}{W}{W}",
        &["Elder", "Sphinx"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Flying, Vigilance, Lifelink])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::create_tokens(token("fra", token_ids::LOTUS), 1),
        )
        .with_text("Whenever you gain life, create a colorless artifact token named Lotus with \"{T}, Sacrifice this token: Add three mana of any one color.\" This ability triggers only once each turn."),
    )
}
