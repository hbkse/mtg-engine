use crate::ids::HORNET_HARASSER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Hornet Harasser: When this creature dies, target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORNET_HARASSER,
        "Hornet Harasser",
        "{2}{B}{B}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, -2),
        )
        .with_text("When this creature dies, target creature gets -2/-2 until end of turn."),
    )
}
