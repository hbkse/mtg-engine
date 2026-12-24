use crate::helpers::*;
use crate::ids::WARP_CORE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::mechanics::station::charge;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Warp Core: When this artifact enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// {1}, {T}: Put two charge counters on target Spacecraft. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WARP_CORE, "Warp Core", "{2}")
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(search_basic_lands(1, CardDestination::Hand)),
            })
            .with_text("When this artifact enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::permanent().subtype("Spacecraft"))],
                put_counters(Objects::Target(0), charge(), 2),
            )
            .with_text("{1}, {T}: Put two charge counters on target Spacecraft. Activate only as a sorcery."),
        )
}
