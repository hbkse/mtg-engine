use crate::helpers::*;
use crate::ids::MAGE_RING_NETWORK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;

// Mage-Ring Network: {T}: Add {C}. {1}, {T}: Put a storage counter on this
// land. {T}, Remove any number of storage counters from this land: Add {C}
// for each storage counter removed this way.
pub fn card() -> CardDefinition {
    let storage = || CounterKind::Named("storage".into());
    CardDefinition::land(MAGE_RING_NETWORK, "Mage-Ring Network")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: storage(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{1}, {T}: Put a storage counter on this land."),
        )
        // Rules 107.3a / 605.3b: X chosen as the mana ability is activated.
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::RemoveXCounters(storage())],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Colorless],
                count: Amount::X,
            }),
        ))
}
