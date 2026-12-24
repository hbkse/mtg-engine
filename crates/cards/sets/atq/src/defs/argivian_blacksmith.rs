use crate::ids::ARGIVIAN_BLACKSMITH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Argivian Blacksmith: {T}: Prevent the next 2 damage that would be dealt to target artifact creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGIVIAN_BLACKSMITH,
        "Argivian Blacksmith",
        "{1}{W}{W}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
        )
        .with_text("{T}: Prevent the next 2 damage that would be dealt to target artifact creature this turn."),
    )
}
