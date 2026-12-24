use crate::helpers::*;
use crate::ids::NIGHT_MARKET_LOOKOUT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Night Market Lookout: Whenever this creature becomes tapped, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHT_MARKET_LOOKOUT,
        "Night Market Lookout",
        "{B}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            drain(1),
        )
        .with_text("Whenever this creature becomes tapped, each opponent loses 1 life and you gain 1 life."),
    )
}
