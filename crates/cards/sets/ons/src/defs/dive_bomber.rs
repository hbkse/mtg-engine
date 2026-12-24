use crate::ids::DIVE_BOMBER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dive Bomber: Flying
// {T}, Sacrifice this creature: It deals 2 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIVE_BOMBER,
        "Dive Bomber",
        "{3}{W}",
        &["Bird", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(2, 0),
        )
        .with_text("{T}, Sacrifice this creature: It deals 2 damage to target attacking or blocking creature."),
    )
}
