use crate::helpers::*;
use crate::ids::NARSTAD_SCRAPPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Narstad Scrapper: {2}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NARSTAD_SCRAPPER,
        "Narstad Scrapper",
        "{5}",
        &["Construct"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(vec![mana("{2}")], vec![], Effect::pump_self(1, 0))
            .with_text("{2}: This creature gets +1/+0 until end of turn."),
    )
}
