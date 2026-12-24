use crate::ids::ESSENCE_OF_ORTHODOXY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Essence of Orthodoxy: Flying
// Whenever this creature or another Phyrexian you control enters, incubate 2. (Create an Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESSENCE_OF_ORTHODOXY,
        "Essence of Orthodoxy",
        "{3}{W}{W}",
        &["Phyrexian"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent()
                    .subtype("Phyrexian")
                    .you_control()
                    .other(),
            ])),
            vec![],
            Effect::incubate(Amount::Fixed(2)),
        )
        .with_text("Whenever this creature or another Phyrexian you control enters, incubate 2."),
    )
}
