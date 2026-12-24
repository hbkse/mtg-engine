use crate::helpers::*;
use crate::ids::MISTFOLK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mistfolk: {U}: Counter target spell that targets this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISTFOLK, "Mistfolk", "{U}{U}", &["Illusion"], 1, 2).with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![TargetSpec::object(ObjectFilter::spell().targeting_source())],
            Effect::counter(0),
        )
        .with_text("{U}: Counter target spell that targets this creature."),
    )
}
