use crate::helpers::*;
use crate::ids::LEONIN_ELDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Leonin Elder: Whenever an artifact enters, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_ELDER,
        "Leonin Elder",
        "{W}",
        &["Cat", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(artifact()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever an artifact enters, you may gain 1 life."),
    )
}
