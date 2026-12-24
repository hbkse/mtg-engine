use crate::ids::RENDING_VOLLEY;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Rending Volley: This spell can't be countered.
// Rending Volley deals 4 damage to target white or blue creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RENDING_VOLLEY, "Rending Volley", "{R}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::White)
                    .color(Color::Blue),
            )],
            Effect::damage(4, 0),
        )
}
