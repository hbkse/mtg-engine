use crate::helpers::*;
use crate::ids::FRY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fry: This spell can't be countered.
// Fry deals 5 damage to target creature or planeswalker that's white or blue.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRY, "Fry", "{1}{R}")
        // Rule 101.2: it can't be countered.
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(
                creature_or_planeswalker()
                    .color(Color::White)
                    .color(Color::Blue),
            )],
            Effect::damage(5, 0),
        )
}
