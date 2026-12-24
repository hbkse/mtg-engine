use crate::ids::WIZARD_MENTOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Wizard Mentor: {T}: Return this creature and target creature you control to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIZARD_MENTOR,
        "Wizard Mentor",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::permanent().this(),
                    ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                ]),
            )),
        )
        .with_text(
            "{T}: Return this creature and target creature you control to their owner's hand.",
        ),
    )
}
