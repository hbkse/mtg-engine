use crate::helpers::*;
use crate::ids::FUNGAL_REACHES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;

// Fungal Reaches: {T}: Add {C}.
// {1}, {T}: Put a storage counter on this land.
// {1}, Remove X storage counters from this land: Add X mana in any combination of {R} and/or {G}.
pub fn card() -> CardDefinition {
    let storage = || named("storage");
    CardDefinition::land(FUNGAL_REACHES, "Fungal Reaches")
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
                vec![ManaType::Red, ManaType::Green],
            )),
        ))
}
