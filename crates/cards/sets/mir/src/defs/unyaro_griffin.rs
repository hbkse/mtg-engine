use crate::helpers::*;
use crate::ids::UNYARO_GRIFFIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Unyaro Griffin: Flying
// Sacrifice this creature: Counter target red instant or sorcery spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNYARO_GRIFFIN,
        "Unyaro Griffin",
        "{3}{W}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                instant_or_sorcery_spell().color(Color::Red),
            )],
            Effect::counter(0),
        )
        .with_text("Sacrifice this creature: Counter target red instant or sorcery spell."),
    )
}
