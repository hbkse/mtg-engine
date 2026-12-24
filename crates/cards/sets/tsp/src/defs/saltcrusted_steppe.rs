use crate::helpers::*;
use crate::ids::SALTCRUSTED_STEPPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;

// Saltcrusted Steppe: {T}: Add {C}.
// {1}, {T}: Put a storage counter on this land.
// {1}, Remove X storage counters from this land: Add X mana in any combination of {G} and/or {W}.
pub fn card() -> CardDefinition {
    let storage = || named("storage");
    CardDefinition::land(SALTCRUSTED_STEPPE, "Saltcrusted Steppe")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                put_counters(Objects::This, storage(), 1),
            )
            .with_text("{1}, {T}: Put a storage counter on this land."),
        )
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::RemoveXCounters(storage())],
            Effect::produce(ManaProduce::any_combination_of(
                Amount::X,
                vec![ManaType::Green, ManaType::White],
            )),
        ))
}
