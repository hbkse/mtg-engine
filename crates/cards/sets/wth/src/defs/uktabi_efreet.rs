use crate::ids::UKTABI_EFREET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Uktabi Efreet: Cumulative upkeep {G} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UKTABI_EFREET,
        "Uktabi Efreet",
        "{2}{G}{G}",
        &["Efreet"],
        5,
        4,
    )
    .with_ability(Ability::cumulative_upkeep("{G}"))
}
