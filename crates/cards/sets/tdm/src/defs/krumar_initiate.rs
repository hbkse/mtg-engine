use crate::helpers::*;
use crate::ids::KRUMAR_INITIATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Krumar Initiate: {X}{B}, {T}, Pay X life: This creature endures X. Activate only as a sorcery. (Put X +1/+1 counters on it or create an X/X white Spirit creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRUMAR_INITIATE,
        "Krumar Initiate",
        "{1}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{X}{B}"), Cost::Tap, Cost::PayXLife],
            vec![],
            Effect::endure(Objects::This, Amount::X),
        )
        .with_text("{X}{B}, {T}, Pay X life: This creature endures X. Activate only as a sorcery."),
    )
}
