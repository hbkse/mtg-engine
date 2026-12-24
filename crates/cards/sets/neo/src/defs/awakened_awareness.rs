use crate::ids::AWAKENED_AWARENESS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Awakened Awareness: Enchant artifact or creature
// When this Aura enters, put X +1/+1 counters on enchanted permanent.
// As long as enchanted permanent is a creature, it has base power and toughness 1/1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        AWAKENED_AWARENESS,
        "Awakened Awareness",
        "{X}{U}{U}",
        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PutCounters {
                on: Objects::Attached,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::X,
            },
        )
        .with_text("When this Aura enters, put X +1/+1 counters on enchanted permanent."),
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::Attached,
            filter: ObjectFilter::creature(),
        },
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_base_pt: Some((1, 1)),
                ..Default::default()
            },
        },
    ))
}
