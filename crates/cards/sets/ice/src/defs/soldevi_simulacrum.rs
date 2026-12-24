use crate::helpers::*;
use crate::ids::SOLDEVI_SIMULACRUM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Soldevi Simulacrum: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// {1}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLDEVI_SIMULACRUM,
        "Soldevi Simulacrum",
        "{4}",
        &["Soldier"],
        2,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::cumulative_upkeep("{1}"))
    .with_ability(
        Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}: This creature gets +1/+0 until end of turn."),
    )
}
