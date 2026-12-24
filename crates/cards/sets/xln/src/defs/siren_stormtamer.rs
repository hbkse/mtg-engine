use crate::helpers::*;
use crate::ids::SIREN_STORMTAMER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Siren Stormtamer: Flying
// {U}, Sacrifice this creature: Counter target spell or ability that targets you or a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIREN_STORMTAMER,
        "Siren Stormtamer",
        "{U}",
        &["Siren", "Pirate", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 115.9b: its targets as they are now.
        Ability::activated(
            vec![Cost::Mana(cost("{U}")), Cost::SacrificeThis],
            vec![TargetSpec::spell_or_ability_that_targets(
                Some(ObjectFilter::creature().you_control()),
                Some(ControllerFilter::You),
            )],
            Effect::counter(0),
        )
        .with_text("{U}, Sacrifice this creature: Counter target spell or ability that targets you or a creature you control."),
    )
}
