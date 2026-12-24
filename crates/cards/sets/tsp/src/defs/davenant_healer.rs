use crate::ids::DAVENANT_HEALER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// D'Avenant Healer: {T}: This creature deals 1 damage to target attacking or blocking creature.
// {T}: Prevent the next 1 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAVENANT_HEALER,
        "D'Avenant Healer",
        "{1}{W}{W}",
        &["Human", "Cleric", "Archer"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target attacking or blocking creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text("{T}: Prevent the next 1 damage that would be dealt to any target this turn."),
    )
}
