use crate::helpers::*;
use crate::ids::CRIMSON_MANTICORE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crimson Manticore: Flying
// {R}, {T}: This creature deals 1 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRIMSON_MANTICORE,
        "Crimson Manticore",
        "{2}{R}{R}",
        &["Manticore"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(1, 0),
        )
        .with_text(
            "{R}, {T}: This creature deals 1 damage to target attacking or blocking creature.",
        ),
    )
}
