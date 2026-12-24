use crate::helpers::*;
use crate::ids::CITY_OF_SHADOWS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;

// City of Shadows: {T}, Exile a creature you control: Put a storage counter on this land.
// {T}: Add {C} for each storage counter on this land.
pub fn card() -> CardDefinition {
    CardDefinition::land(CITY_OF_SHADOWS, "City of Shadows")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::ExileMatching(creatures_you_control())],
                vec![],
                put_counters(Objects::This, named("storage"), 1),
            )
            .with_text("{T}, Exile a creature you control: Put a storage counter on this land."),
        )
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChoiceCounted {
                options: vec![ManaType::Colorless],
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("storage")),
                },
            },
        )))
}
