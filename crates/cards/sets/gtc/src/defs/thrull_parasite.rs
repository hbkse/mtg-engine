use crate::helpers::*;
use crate::ids::THRULL_PARASITE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Thrull Parasite: Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
// {T}, Pay 2 life: Remove a counter from target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THRULL_PARASITE, "Thrull Parasite", "{B}", &["Thrull"], 1, 1)
        .with_ability(Ability::extort())
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::PayLife(2)],
                vec![TargetSpec::object(nonland_permanent())],
                Effect::RemoveCountersOfAnyKind {
                    from: Objects::Target(0),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{T}, Pay 2 life: Remove a counter from target nonland permanent."),
        )
}
