use crate::helpers::*;
use crate::ids::AVEN_ARCHER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aven Archer: Flying
// {2}{W}, {T}: This creature deals 2 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_ARCHER,
        "Aven Archer",
        "{3}{W}{W}",
        &["Bird", "Soldier", "Archer"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(2, 0),
        )
        .with_text(
            "{2}{W}, {T}: This creature deals 2 damage to target attacking or blocking creature.",
        ),
    )
}
