use crate::ids::TILLER_OF_FLESH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Tiller of Flesh: Whenever you cast a spell that targets one or more permanents, incubate 2. (Create an Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TILLER_OF_FLESH,
        "Tiller of Flesh",
        "{3}{W}",
        &["Phyrexian", "Knight"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().targeting(ObjectFilter::permanent()),
            ),
            vec![],
            Effect::incubate(Amount::Fixed(2)),
        )
        .with_text("Whenever you cast a spell that targets one or more permanents, incubate 2."),
    )
}
