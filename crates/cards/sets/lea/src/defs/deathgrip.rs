use crate::helpers::*;
use crate::ids::DEATHGRIP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deathgrip: {B}{B}: Counter target green spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEATHGRIP, "Deathgrip", "{B}{B}").with_ability(
        Ability::activated(
            vec![mana("{B}{B}")],
            vec![TargetSpec::object(
                ObjectFilter::spell().color(Color::Green),
            )],
            Effect::counter(0),
        )
        .with_text("{B}{B}: Counter target green spell."),
    )
}
