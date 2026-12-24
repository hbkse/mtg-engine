use crate::helpers::mana;
use crate::ids::ROTATING_FIREPLACE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Rotating Fireplace: This artifact enters tapped with a time counter on it.
// {T}: Add an amount of {C} equal to the number of time counters on this artifact.
// {4}, {T}: Time travel. Activate only as a sorcery. (For each suspended card you own and each permanent you control with a time counter on it, you may add or remove a time counter.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ROTATING_FIREPLACE, "Rotating Fireplace", "{3}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::time(),
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Colorless],
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::time()),
                },
            }),
        ))
        .with_ability(
            Ability::activated_sorcery(vec![mana("{4}"), Cost::Tap], vec![], Effect::time_travel())
                .with_text("{4}, {T}: Time travel. Activate only as a sorcery."),
        )
}
