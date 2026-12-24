use crate::helpers::*;
use crate::ids::DOUSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Douse: {1}{U}: Counter target red spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DOUSE, "Douse", "{2}{U}").with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::object(ObjectFilter::spell().color(Color::Red))],
            Effect::counter(0),
        )
        .with_text("{1}{U}: Counter target red spell."),
    )
}
