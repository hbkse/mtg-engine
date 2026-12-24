use crate::ids::ABUNA_ACOLYTE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Abuna Acolyte: {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// {T}: Prevent the next 2 damage that would be dealt to target artifact creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABUNA_ACOLYTE,
        "Abuna Acolyte",
        "{1}{W}",
        &["Cat", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text("{T}: Prevent the next 1 damage that would be dealt to any target this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
        )
        .with_text(
            "{T}: Prevent the next 2 damage that would be dealt to target artifact creature this turn.",
        ),
    )
}
