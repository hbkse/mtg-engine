use crate::helpers::instant_or_sorcery_spell;
use crate::ids::GOBLIN_FLECTOMANCER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Goblin Flectomancer: Sacrifice this creature: You may change the targets of target instant or sorcery spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_FLECTOMANCER,
        "Goblin Flectomancer",
        "{U}{R}{R}",
        &["Goblin", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            // Rule 115.7a: all of its targets change, or none does.
            Effect::Optional {
                effect: Box::new(Effect::ChangeTheTargetsOfTarget { target: 0 }),
            },
        )
        .with_text("Sacrifice this creature: You may change the targets of target instant or sorcery spell."),
    )
}
