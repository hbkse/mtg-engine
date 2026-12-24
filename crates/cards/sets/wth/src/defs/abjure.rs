use crate::ids::ABJURE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Abjure: As an additional cost to cast this spell, sacrifice a blue permanent.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABJURE, "Abjure", "{U}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent().color(Color::Blue).you_control(),
        )))
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
