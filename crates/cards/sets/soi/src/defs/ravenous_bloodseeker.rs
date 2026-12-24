use crate::ids::RAVENOUS_BLOODSEEKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ravenous Bloodseeker: Discard a card: This creature gets +2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_BLOODSEEKER,
        "Ravenous Bloodseeker",
        "{1}{R}",
        &["Vampire", "Berserker"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(vec![Cost::DiscardCard], vec![], Effect::pump_self(2, -2))
            .with_text("Discard a card: This creature gets +2/-2 until end of turn."),
    )
}
