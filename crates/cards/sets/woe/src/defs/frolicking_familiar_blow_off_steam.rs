use crate::helpers::*;
use crate::ids::FROLICKING_FAMILIAR_BLOW_OFF_STEAM;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Frolicking Familiar: Flying
// Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn.
// // Blow Off Steam: Blow Off Steam deals 1 damage to any target. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FROLICKING_FAMILIAR_BLOW_OFF_STEAM,
        "Frolicking Familiar",
        "{2}{U}",
        &["Otter", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(instant_or_sorcery_spell()),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn."),
    )
    .with_adventure(
        CardDefinition::instant(
            FROLICKING_FAMILIAR_BLOW_OFF_STEAM,
            "Blow Off Steam",
            "{R}",
        )
        .with_subtypes(&["Adventure"])
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0)),
    )
}
